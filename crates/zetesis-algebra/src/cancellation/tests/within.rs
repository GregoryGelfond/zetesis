use super::super::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Error {
    Caller(u64),
    Stop(Stop),
}

impl Refusal for Error {
    fn is_resource_refusal(&self) -> bool {
        matches!(self, Self::Stop(stop) if stop.is_resource_refusal())
    }
    fn from_stop(stop: Stop) -> Self {
        Self::Stop(stop)
    }
}

struct Account {
    permits: u64,
    charged: u64,
    refunds: u64,
}

impl Quota for Account {
    type Error = Error;
    fn reserve(&mut self, wanted: u64) -> Result<u64, Error> {
        if self.permits == 0 {
            return Err(Error::Caller(71));
        }
        let grant = self.permits.min(wanted);
        self.permits -= grant;
        self.charged += grant;
        Ok(grant)
    }
    fn refund(&mut self, unspent: u64) {
        self.permits += unspent;
        self.charged -= unspent;
        self.refunds += unspent;
    }
}

#[test]
fn zero_source_does_not_call_or_reserve() {
    let mut account = Account {
        permits: 0,
        charged: 0,
        refunds: 0,
    };
    let mut meter = Meter::reserved(&mut account);
    assert_eq!(
        meter.within(&mut 0, |_| panic!("zero source")),
        Ok(None::<()>)
    );
    assert_eq!(meter.charged(), 0);
}

#[test]
fn source_prefix_is_not_a_second_global_charge() {
    for allowance in 0..=20 {
        let mut meter = Meter::local(30);
        let mut remaining = allowance;
        let mut visits = 0;
        let outcome = meter.within(&mut remaining, |meter| {
            for _ in 0..20 {
                meter.tick()?;
                visits += 1;
            }
            Ok(visits)
        });
        assert_eq!(visits, allowance);
        assert_eq!(meter.charged(), allowance);
        assert_eq!(remaining, 0);
        assert_eq!(meter.limit(), 30);
        assert_eq!(outcome, Ok((allowance == 20).then_some(20)));
        meter.tick().unwrap();
        assert_eq!(meter.charged(), allowance + 1);
    }
}

#[test]
fn global_and_caller_refusals_keep_their_provenance() {
    let mut meter = Meter::local(2);
    let mut remaining = 5;
    assert_eq!(
        meter.within(&mut remaining, |meter| {
            meter.tick()?;
            meter.tick()?;
            meter.tick()
        }),
        Err(Failure::Stopped(Stop::WorkLimit))
    );
    assert_eq!((remaining, meter.charged()), (3, 2));
    let mut account = Account {
        permits: 2,
        charged: 0,
        refunds: 0,
    };
    let mut meter = Meter::reserved(&mut account);
    let mut remaining = 5;
    assert_eq!(
        meter.within(&mut remaining, |meter| {
            meter.tick()?;
            meter.tick()?;
            meter.tick()
        }),
        Err(Failure::Refused(Error::Caller(71)))
    );
    assert_eq!((remaining, meter.charged()), (3, 2));
}

#[test]
fn bounded_admission_counts_actual_and_restores_hidden_grants() {
    let mut account = Account {
        permits: 256,
        charged: 0,
        refunds: 0,
    };
    let mut meter = Meter::reserved(&mut account);
    let mut remaining = 10;
    assert_eq!(
        meter.within(&mut remaining, |meter| {
            meter.bounded(10, || ((), 3))?;
            assert_eq!(meter.remaining(), 7);
            meter.bounded(8, || panic!("source did not admit the kernel"))
        }),
        Ok(None::<()>)
    );
    assert_eq!((remaining, meter.charged(), meter.remaining()), (7, 3, 253));
    meter.refund();
    assert_eq!((account.charged, account.refunds), (3, 253));
}

#[test]
fn nested_scopes_preserve_the_owner_of_a_refusal() {
    for (outer, inner, outer_declines) in [(2, 5, true), (5, 2, false), (2, 2, false)] {
        let mut meter = Meter::local(20);
        let mut a = outer;
        let mut b = inner;
        let result = meter.within(&mut a, |meter| {
            meter.within(&mut b, |meter| {
                for _ in 0..3 {
                    meter.tick()?;
                }
                Ok(())
            })
        });
        assert_eq!(
            result,
            if outer_declines {
                Ok(None)
            } else {
                Ok(Some(None))
            }
        );
        assert_eq!(
            (a, b, meter.charged(), meter.limit()),
            (outer - 2, inner - 2, 2, 20)
        );
    }
}

#[test]
fn controls_and_unwinding_preserve_existing_receipts() {
    let cancellation = Cancellation::default();
    cancellation.cancel();
    let mut remaining = 3;
    let result = cancellation.metered(20, |meter| meter.within(&mut remaining, Meter::tick));
    assert_eq!(result.result, Err(Failure::Stopped(Stop::Cancelled)));
    assert_eq!((result.charged, remaining), (0, 3));

    let mut account = Account {
        permits: 256,
        charged: 0,
        refunds: 0,
    };
    {
        let mut meter = Meter::reserved(&mut account);
        let mut remaining = 10;
        assert!(
            catch_unwind(AssertUnwindSafe(|| {
                let _: Result<Option<()>, _> = meter.within(&mut remaining, |meter| {
                    meter.tick()?;
                    meter.bounded(5, || panic!("no actual receipt"))
                });
            }))
            .is_err()
        );
        assert_eq!((remaining, meter.charged(), meter.remaining()), (9, 1, 255));
    }
    assert_eq!((account.charged, account.refunds), (256, 0));
}

#[test]
fn global_counter_overflow_is_not_a_source_decline() {
    for allowance in [1, 10] {
        let mut meter = Meter::local(u64::MAX);
        meter.count.value = u64::MAX - 1;
        let mut remaining = allowance;
        assert_eq!(
            meter.within(&mut remaining, |meter| {
                meter.bounded(2, || panic!("counter cannot represent this"))
            }),
            Err::<Option<()>, _>(Failure::Stopped(Stop::WorkLimit))
        );
        assert_eq!((meter.charged(), remaining), (u64::MAX - 1, allowance));
    }
}

#[test]
fn scoped_absorb_keeps_the_original_overrun_control_poll() {
    let cancellation = Cancellation::default();
    let mut remaining = 1;
    let result = cancellation.metered(20, |meter| {
        meter.within(&mut remaining, |meter| {
            cancellation.cancel();
            meter
                .absorb(2)
                .map_err(|error| Failure::Stopped(error.into_stop()))
        })
    });
    assert_eq!(result.result, Err(Failure::Stopped(Stop::Cancelled)));
    assert_eq!((remaining, result.charged), (0, 1));
}

#[test]
fn an_unmarked_work_limit_is_not_an_optional_decline() {
    let mut meter = Meter::local(20);
    let mut remaining = 2;
    assert_eq!(
        meter.within(&mut remaining, |meter| {
            meter.tick()?;
            Err::<(), _>(Failure::Stopped(Stop::WorkLimit))
        }),
        Err(Failure::Stopped(Stop::WorkLimit))
    );
    assert_eq!((remaining, meter.charged()), (1, 1));
}
