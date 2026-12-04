# 0010 Standing bar

**Status:** Accepted

**Date:** 2026-12-04

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 9:05 AM America/Chicago: "we should always be striving to build things at a mission-critical level, so for example our parsers etc. should be able to provide diagnostics with rust-analyzer/rustc as the floor in terms of quality and be bulletproof. we should also design all of our systems using KR (knowledge representation principles) and as libraries first - there should be notes in both zetesis and themelios for this as well as the working-with-gregory.md file on ~/Desktop"
Picked, 9:07 AM America/Chicago: "we also should embrace having single sources of truth in the code so we will use MVC principles as well - this dovetails with Einstein's Razor and the other engineering principles but is a bit different as well"
Meaning: operationalization by Zetesis Architect (design of record):

1. **Mission-critical.** Foreign input never panics, and doors and parsers are bulletproof, backed by fuzz and
   property tests, with resource bounds on untrusted input.
2. **Diagnostics at the rustc/rust-analyzer floor or better.** That means exact primary and secondary spans,
   stable codes, labels with notes and help, machine-applicable suggestions where possible, recovery so one
   run reports more than the first error, and structured output that tools can read.
3. **KR-first and library-first.** Start from the fundamental objects and the questions asked of them. Every
   capability goes through a typed library API before the CLI, with no clap, process or global I/O required of
   consumers.
4. **Single source of truth by MVC.** Each fact lives in exactly one model, the typed domain state. Views
   (CLI output, rendered diagnostics, `#show` display, generated docs) only read and render it. Controllers
   (doors, the CLI, adapters such as the themelios Backend over Session) map requests onto the model and add
   no semantics. A duplicate mechanism needs its own ruling. This sits beside Einstein's Razor but is a
   separate requirement, because it is about where truth lives, not about minimality.

## Context

On 2026-12-04, at 9:05 and 9:07 AM America/Chicago, Gregory typed two standing-bar statements, relayed by
Chief of Staff. They apply to zetesis and to themelios, and he asked that notes exist in both repositories
and in `working-with-gregory.md` on the Desktop.

At 0.9.0, library-first is stated in CONTRIBUTING and AGENTS.md: a consumer uses a capability without clap
options, process invocation, global I/O or parsing rendered prose, and the CLI maps arguments, loads sources
and presents results. [PR #38](https://github.com/GregoryGelfond/zetesis/pull/38) puts the bar in one place: a
"Standing bar" section of `AGENTS.md`, in our own words, that links to this ruling. Its library-first and
single-source points restore CONTRIBUTING's library-first rules word for word: nothing required of consumers
beyond the library, views derived from the typed values, a CLI that only maps arguments, loads sources, selects
views and handles exit, and the typed models, faults, limits and outcomes that belong to the capability.
CONTRIBUTING's library-first paragraph and the matching `AGENTS.md` sentences become pointers to that section.
This Context was later corrected to describe #38 as revised after Crucible's first review: a factual
synchronisation, not a change to the ruling.
[0001](0001-single-session-api.md) already organizes the session API around the fundamental objects and the
questions asked of them. This ruling is the design of record that binds those practices, adds the
mission-critical and diagnostic floor, and states the MVC single-source rule as a separate requirement from
minimality.

## Ruling

The standing bar is the Meaning above, as the design of record:

1. Foreign input never panics. Doors and parsers are bulletproof, backed by fuzz and property tests, with
   resource bounds on untrusted input.
2. Diagnostics meet or exceed the rustc and rust-analyzer floor: exact primary and secondary spans, stable
   codes, labels with notes and help, machine-applicable suggestions where possible, recovery so one run
   reports more than the first error, and structured output that tools can read.
3. Design starts from the fundamental objects and the questions asked of them. Every capability goes through
   a typed library API before the CLI, with no clap, process or global I/O required of consumers.
4. Each fact lives in exactly one model, the typed domain state. Views only read and render it. Controllers
   map requests onto the model and add no semantics. A duplicate mechanism needs its own ruling.

## Consequences

- The bar binds subsequent design and implementation in this repository.
- zetesis AGENTS.md carries the bar in our own words and links here (PR #38). `working-with-gregory.md` is
  Chief of Staff's file and is already updated.
- A new capability that is only a CLI flag, a view that invents facts the model does not hold, or a parser
  that panics on foreign input, is a defect against this ruling. A duplicate source of truth needs its own
  ruling. Diagnostics below the rustc and rust-analyzer floor are a gap, not a style choice.
- themelios is a separate repository; this ruling does not edit it. The same bar is meant to be recorded
  there.

## 0.9.0 compatibility

Not breaking. The bar binds work on `main` for post-0.9 releases and never touches the `v0.9.0` tag or its
artifacts ([0008](0008-preserve-0.9.0.md)). Existing 0.9.0 APIs stay as they are. New diagnostic or library
surface lands additively.

## Implementation notes

For Forge:

1. Point [PR #38](https://github.com/GregoryGelfond/zetesis/pull/38) at this file: AGENTS.md states the bar
   in our own words and links to `docs/rulings/0010-standing-bar.md`; it does not quote Gregory, and the
   library-first rules it absorbs are kept verbatim. Acceptance:
   the link check in `scripts/check.sh portable` resolves that path, and no file outside `docs/rulings/`
   quotes the Decision's `Picked:` lines.
2. Do not edit `working-with-gregory.md`; it is Chief of Staff's file and is already updated. themelios notes
   are outside this repository.
3. New doors and parsers: no panic on foreign input, a fuzz or property test, and a resource bound, as
   acceptance for any admission change. Diagnostics work is scheduled separately and is measured against
   Ruling 2.
