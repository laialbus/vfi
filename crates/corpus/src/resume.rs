//! Carrying on a pass that stopped: whether it may be carried on, and which
//! filers each step is handed when it is.

use vfi_analyze::{Settings, analyze};
use vfi_fetch::ledger::{FilerKey, FilerLedger, Pass, Record, Step, Unkept, Verdict};
use vfi_store::Reads;

use crate::ledger::Handle;
use crate::stored::REGISTRY;
use crate::{Halted, Run, Unresumable, alike, key_of};

/// Whether the run may be resumed under `settings` and the registry `version`.
///
/// One filer is compared: one whose latest `stored` verdict is an Admitted one
/// of this run, so its kept hand-over is under the run's premises and nothing
/// has rewritten it since. A run with no Admitted verdict stored nothing, and
/// goes on.
pub(crate) fn check<L: FilerLedger, S: Reads>(
    ledger: &L,
    store: &S,
    pass: Pass,
    settings: &Settings,
    version: &str,
) -> Result<Result<(), Unresumable>, Halted> {
    let mut wrote = false;
    for held in store.held().map_err(Halted::Unread)? {
        let verdicts = ledger
            .verdicts(&key_of(held.cik()))
            .map_err(Halted::Unkept)?;
        let stored: Vec<&Record> = verdicts
            .iter()
            .filter(|record| record.step() == Step::Stored)
            .collect();
        let admitted = |record: &&Record| {
            record.when().pass() == pass && matches!(record.verdict(), Verdict::Admitted(_))
        };
        if !stored.iter().any(admitted) {
            continue;
        }
        wrote = true;

        let Some(latest) = stored.last().filter(|record| admitted(record)) else {
            continue;
        };
        let Some(kept) = store.read(held.cik()).map_err(Halted::Unread)? else {
            continue;
        };
        let ours = analyze(kept.handover().history().clone(), None, settings)
            .map_err(Halted::AnotherFiler)?;
        let premises = !alike(ours.premises(), kept.handover().premises());
        let registry = latest
            .verdict()
            .reason()
            .judged_on()
            .iter()
            .find(|judged| judged.what() == REGISTRY)
            .is_none_or(|judged| judged.value() != version);

        return Ok(match premises || registry {
            true => Err(Unresumable::Differs { premises, registry }),
            false => Ok(()),
        });
    }

    Ok(match wrote {
        true => Err(Unresumable::NoneComparable),
        false => Ok(()),
    })
}

/// The filers `step`, one of the three after the seed step, is handed: those
/// the step before it admitted in this run. Where the run resumes, only those
/// of them with no verdict at `step` in this run, and at the facts step also
/// those it admitted that have no `stored` verdict, since their facts went
/// nowhere.
///
/// A step reads the latest verdict of the step before it, of whichever run, so
/// a filer the gate did not admit in this run would otherwise still meet the
/// facts step on a history verdict of an earlier one.
pub(crate) fn handed<L: FilerLedger>(
    handle: &Handle<'_, L>,
    run: Run,
    considered: &[FilerKey],
    step: Step,
) -> Result<Vec<FilerKey>, Unkept> {
    let before = match step {
        Step::Metadata => Step::Seed,
        Step::History => Step::Metadata,
        _ => Step::History,
    };
    let admitted = |record: &Record| matches!(record.verdict(), Verdict::Admitted(_));

    let mut handed = Vec::new();
    for filer in considered {
        let verdicts = handle.verdicts_of(filer)?;
        let latest = |step: Step| {
            verdicts
                .iter()
                .rev()
                .find(|record| record.step() == step && record.when().pass() == run.pass)
        };
        if run.resumes {
            if latest(step).is_some() {
                handle.already(step, filer);
            }
            if step == Step::Facts && latest(Step::Stored).is_some() {
                handle.already(Step::Stored, filer);
            }
        }

        if !latest(before).is_some_and(admitted) {
            continue;
        }
        let goes = !run.resumes
            || match latest(step) {
                None => true,
                Some(record) => {
                    step == Step::Facts && admitted(record) && latest(Step::Stored).is_none()
                }
            };
        if goes {
            handed.push(filer.clone());
        }
    }
    Ok(handed)
}
