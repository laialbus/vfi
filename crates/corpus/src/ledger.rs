//! The one handle on the ledger that a pass, its funnel steps and its facts
//! callback all record through.
//!
//! A funnel step holds the ledger it is handed for as long as it runs, and the
//! facts callback records inside the facts step, so the two cannot each hold
//! the caller's ledger. They share this handle instead, as `Shared` does in
//! `crates/fetch/tests/funnel.rs`.
//!
//! Every record passes through here, so progress is counted here: the step,
//! and how many filers have a verdict at it in this run.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use vfi_fetch::ledger::{FilerKey, FilerLedger, Record, Step, Unkept};

use crate::Run;

pub(crate) struct Handle<'a, L>(Rc<RefCell<Inner<'a, L>>>);

struct Inner<'a, L> {
    ledger: &'a mut L,
    run: Run,
    /// Per step, the filers with a verdict at it in this run.
    held: BTreeMap<Step, BTreeSet<FilerKey>>,
    progress: &'a mut (dyn FnMut(Step, u64) + 'a),
}

impl<L> Clone for Handle<'_, L> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<'a, L: FilerLedger> Handle<'a, L> {
    pub(crate) fn new(
        ledger: &'a mut L,
        run: Run,
        progress: &'a mut (dyn FnMut(Step, u64) + 'a),
    ) -> Self {
        Self(Rc::new(RefCell::new(Inner {
            ledger,
            run,
            held: BTreeMap::new(),
            progress,
        })))
    }

    /// Every verdict on record for `filer`, oldest first.
    pub(crate) fn verdicts_of(&self, filer: &FilerKey) -> Result<Vec<Record>, Unkept> {
        self.0.borrow().ledger.verdicts(filer)
    }

    /// That `filer` already has a verdict at `step` in this run, recorded by
    /// the call this one resumes, so the count starts from it.
    pub(crate) fn already(&self, step: Step, filer: &FilerKey) {
        self.0
            .borrow_mut()
            .held
            .entry(step)
            .or_default()
            .insert(filer.clone());
    }
}

impl<L: FilerLedger> FilerLedger for Handle<'_, L> {
    /// On a resume, the seed step meets every entry again. An entry that
    /// already has a seed verdict in this run keeps it, and nothing is
    /// recorded twice; the funnel reads the one on record.
    fn record(&mut self, verdict: Record) -> Result<(), Unkept> {
        let mut inner = self.0.borrow_mut();
        let step = verdict.step();
        let filer = verdict.filer().key().clone();
        let pass = inner.run.pass;

        if inner.run.resumes && step == Step::Seed {
            let seeded = inner
                .ledger
                .verdicts(&filer)?
                .iter()
                .any(|record| record.step() == Step::Seed && record.when().pass() == pass);
            if seeded {
                inner.held.entry(step).or_default().insert(filer);
                return Ok(());
            }
        }

        inner.ledger.record(verdict)?;
        let held = inner.held.entry(step).or_default();
        held.insert(filer);
        let count = u64::try_from(held.len()).unwrap_or(u64::MAX);
        (inner.progress)(step, count);
        Ok(())
    }

    fn verdicts(&self, filer: &FilerKey) -> Result<Vec<Record>, Unkept> {
        self.verdicts_of(filer)
    }
}
