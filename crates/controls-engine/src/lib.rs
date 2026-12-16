//! A fixed, in-memory note for exercising explicit commands without a desktop.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Intent {
    Create,
    Delete,
    Send,
    Submit,
}

impl Intent {
    pub fn parse(command: &str) -> Option<Self> {
        match command {
            "create demo note" => Some(Self::Create),
            "delete demo note" => Some(Self::Delete),
            "send demo note" => Some(Self::Send),
            "submit demo note" => Some(Self::Submit),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Step {
    NewNote,
    FillNote,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Done,
    Cancelled,
    Refused,
    Unsupported,
}

/// One handle per request. Cancelling any clone stops all remaining steps.
#[derive(Clone, Default)]
pub struct CancelHandle(Arc<AtomicBool>);

impl CancelHandle {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

#[derive(Default)]
pub struct Fixture {
    note: Option<&'static str>,
}

impl Fixture {
    pub fn note(&self) -> Option<&'static str> {
        self.note
    }

    /// Report steps only after applying them. A stopped request never rolls back
    /// an already visible step or queues work for the next request.
    #[must_use]
    pub fn run(
        &mut self,
        intent: Intent,
        stop: &CancelHandle,
        ready: impl Fn() -> bool,
        mut applied: impl FnMut(Step),
    ) -> Outcome {
        match intent {
            Intent::Create if self.note.is_none() => {}
            Intent::Create | Intent::Delete | Intent::Send | Intent::Submit => {
                return Outcome::Refused;
            }
        }
        for step in [Step::NewNote, Step::FillNote] {
            if !ready() {
                return Outcome::Refused;
            }
            if stop.0.load(Ordering::SeqCst) {
                return Outcome::Cancelled;
            }
            self.note = Some(match step {
                Step::NewNote => "",
                Step::FillNote => "One Rust engine.",
            });
            applied(step);
        }
        Outcome::Done
    }
}
