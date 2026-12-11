//! Pre-raise source restrictions and bounded iterative syntax traversal.

use themelios_syntax::ast::{self, AstToken};
use themelios_syntax::parse::Parse;
use themelios_syntax::tree::{AstNode, NodeOrToken, SyntaxKind, TextRange};

use crate::diagnostic::unsupported;
use crate::{AdmissionFailure, AdmissionOptions, InputLimit, ProfileFeature};

/// Check the complete syntax walk before inspecting source statements. This
/// preserves node/depth failures ahead of statement-profile failures.
pub(crate) fn check_formula(
    parsed: &Parse<ast::Program>,
    options: AdmissionOptions,
    includes: bool,
) -> Result<usize, AdmissionFailure> {
    check_formula_extent(parsed, options, includes).map(|extent| extent.nodes)
}

/// The syntax nodes a checked parse visited and its deepest nesting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Extent {
    pub nodes: usize,
    pub depth: usize,
}

/// [`check_formula`], also reporting the deepest nesting it saw.
pub(crate) fn check_formula_extent(
    parsed: &Parse<ast::Program>,
    options: AdmissionOptions,
    includes: bool,
) -> Result<Extent, AdmissionFailure> {
    let extent = check_traversal(parsed, options)?;
    for statement in parsed.tree().statements() {
        check_statement(&statement, parsed, options, includes)?;
    }
    Ok(extent)
}

fn check_statement(
    statement: &ast::Statement,
    parsed: &Parse<ast::Program>,
    options: AdmissionOptions,
    includes: bool,
) -> Result<(), AdmissionFailure> {
    if let ast::Statement::ProgramPart(part) = statement {
        check_program_part(part, parsed)?;
        return Ok(());
    }
    if matches!(statement, ast::Statement::Const(_)) {
        return Ok(());
    }
    if matches!(
        statement,
        ast::Statement::Defined(_) | ast::Statement::Show(_) | ast::Statement::Project(_)
    ) {
        let body = match statement {
            ast::Statement::Show(show) => show.body(),
            ast::Statement::Project(project) => project.body(),
            _ => None,
        };
        if let Some(body) = body {
            for (index, element) in body.elements().enumerate() {
                if index >= options.max_body_elements {
                    return Err(AdmissionFailure::Limit {
                        resource: InputLimit::BodyElements,
                        limit: options.max_body_elements,
                        observed: index + 1,
                        location: parsed.location(element.syntax().text_range()).into(),
                    });
                }
            }
        }
        return Ok(());
    }
    if let ast::Statement::WeakConstraint(weak) = statement {
        check_weak(weak, parsed, options)?;
        return Ok(());
    }
    if matches!(statement, ast::Statement::Optimize(_)) {
        return Ok(());
    }
    if includes && matches!(statement, ast::Statement::Include(_)) {
        return Ok(());
    }
    let ast::Statement::Rule(rule) = statement else {
        return Err(unsupported(
            ProfileFeature::Statement,
            parsed.location(statement.syntax().text_range()),
        ));
    };
    match rule.head() {
        None
        | Some(ast::Head::Literal(_) | ast::Head::Aggregate(_) | ast::Head::Disjunction(_)) => {}
        Some(head) => {
            return Err(unsupported(
                ProfileFeature::Head,
                parsed.location(head.syntax().text_range()),
            ));
        }
    }
    if let Some(body) = rule.body() {
        for (index, element) in body.elements().enumerate() {
            let location = parsed.location(element.syntax().text_range());
            if index >= options.max_body_elements {
                return Err(AdmissionFailure::Limit {
                    resource: InputLimit::BodyElements,
                    limit: options.max_body_elements,
                    observed: index + 1,
                    location: location.into(),
                });
            }
            if !matches!(
                element,
                ast::BodyElement::Literal(_)
                    | ast::BodyElement::Aggregate(_)
                    | ast::BodyElement::ConditionalLiteral(_)
            ) {
                return Err(unsupported(ProfileFeature::BodyElement, location));
            }
        }
    }
    Ok(())
}

fn check_program_part(
    part: &ast::ProgramStatement,
    parsed: &Parse<ast::Program>,
) -> Result<(), AdmissionFailure> {
    // Raising merges repeated base sections and may erase empty parts.
    // Check every original delimiter before that representation change.
    let base = part.name().is_some_and(|name| name.text() == "base");
    let parameterless = part
        .parameters()
        .is_none_or(|parameters| parameters.names().next().is_none());
    if !base || !parameterless {
        return Err(unsupported(
            ProfileFeature::ProgramPart,
            parsed.location(part.syntax().text_range()),
        ));
    }
    Ok(())
}

/// The node count and depth checks and the observation-only term kinds, over
/// the tree in preorder. The walk reads the shared green tree in place and
/// tracks each node's offset itself, so it creates no node cursor; a refused
/// node's range is resolved only for its diagnostic.
fn check_traversal(
    parsed: &Parse<ast::Program>,
    options: AdmissionOptions,
) -> Result<Extent, AdmissionFailure> {
    let root = parsed.syntax();
    let mut observation_depth = None;
    let mut count = 0;
    let mut deepest = 0;
    let mut offset = root.text_range().start();
    let mut node = (root.green(), offset);
    // The children still to visit of each open node, outermost first.
    let mut open = Vec::new();
    loop {
        let (green, start) = node;
        count += 1;
        let depth = open.len() + 1;
        deepest = deepest.max(depth);
        let kind = green.kind().0;
        if kind == SyntaxKind::SHOW_STATEMENT as u16 {
            observation_depth = Some(depth);
        }
        check_node(
            kind,
            TextRange::at(start, green.text_len()),
            parsed,
            options,
            observation_depth.is_some(),
            count,
            depth,
        )?;
        open.push(green.children());
        // Advance to the next node in preorder, leaving every finished node.
        let next = loop {
            let Some(children) = open.last_mut() else {
                break None;
            };
            match children.next() {
                Some(NodeOrToken::Node(child)) => break Some((child, offset)),
                Some(NodeOrToken::Token(token)) => offset += token.text_len(),
                None => {
                    if observation_depth == Some(open.len()) {
                        observation_depth = None;
                    }
                    open.pop();
                }
            }
        };
        match next {
            Some(child) => node = child,
            None => {
                return Ok(Extent {
                    nodes: count,
                    depth: deepest,
                });
            }
        }
    }
}

fn check_node(
    kind: u16,
    range: TextRange,
    parsed: &Parse<ast::Program>,
    options: AdmissionOptions,
    observation: bool,
    count: usize,
    depth: usize,
) -> Result<(), AdmissionFailure> {
    for (resource, observed, limit) in [
        (InputLimit::SyntaxNodes, count, options.max_syntax_nodes),
        (InputLimit::SyntaxDepth, depth, options.max_syntax_depth),
    ] {
        if observed > limit {
            return Err(AdmissionFailure::Limit {
                resource,
                limit,
                observed,
                location: parsed.location(range).into(),
            });
        }
    }
    if !observation
        && (kind == SyntaxKind::EXTERNAL_TERM as u16 || kind == SyntaxKind::SPLICE_TERM as u16)
    {
        return Err(unsupported(ProfileFeature::Term, parsed.location(range)));
    }
    Ok(())
}

fn check_weak(
    weak: &ast::WeakConstraint,
    parsed: &Parse<ast::Program>,
    options: AdmissionOptions,
) -> Result<(), AdmissionFailure> {
    if let Some(body) = weak.body() {
        for (index, element) in body.elements().enumerate() {
            let location = parsed.location(element.syntax().text_range());
            if index >= options.max_body_elements {
                return Err(AdmissionFailure::Limit {
                    resource: InputLimit::BodyElements,
                    limit: options.max_body_elements,
                    observed: index + 1,
                    location: location.into(),
                });
            }
            if !matches!(
                element,
                ast::BodyElement::Literal(_)
                    | ast::BodyElement::Aggregate(_)
                    | ast::BodyElement::ConditionalLiteral(_)
            ) {
                return Err(unsupported(ProfileFeature::Objective, location));
            }
        }
    }
    Ok(())
}
