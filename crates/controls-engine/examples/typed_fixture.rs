//! Standalone in-memory demo. Only the fixed synthetic note can be created.
use controls_engine::{CancelHandle, Fixture, Intent, Outcome};

fn main() -> std::process::ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (Some(arg), None) = (args.next(), args.next()) else {
        eprintln!("Provide one quoted command, e.g. 'create demo note'.");
        return std::process::ExitCode::FAILURE;
    };
    let Some(intent) = arg.to_str().and_then(Intent::parse) else {
        eprintln!("Unsupported fixture command");
        return std::process::ExitCode::FAILURE;
    };
    let mut fixture = Fixture::default();
    let outcome = fixture.run(
        intent,
        &CancelHandle::default(),
        || true,
        |step| println!("{step:?}"),
    );
    println!("{outcome:?} {:?}", fixture.note());
    if outcome == Outcome::Done {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use controls_engine::Step;

    #[test]
    fn create_then_refuse_protected_commands_without_touching_the_note() {
        let mut fixture = Fixture::default();
        let stop = CancelHandle::default();
        let mut steps = Vec::new();
        let Some(create) = Intent::parse("create demo note") else {
            panic!("missing create intent");
        };
        assert_eq!(
            fixture.run(create, &stop, || true, |s| steps.push(s)),
            Outcome::Done
        );
        assert_eq!(steps, [Step::NewNote, Step::FillNote]);
        assert_eq!(fixture.note(), Some("One Rust engine."));
        let mut empty = Fixture::default();
        for (command, intent) in [
            ("delete demo note", Intent::Delete),
            ("send demo note", Intent::Send),
            ("submit demo note", Intent::Submit),
        ] {
            assert_eq!(Intent::parse(command), Some(intent));
            assert_eq!(
                empty.run(intent, &stop, || true, |_| panic!("protected action")),
                Outcome::Refused
            );
            assert_eq!(empty.note(), None);
            assert_eq!(
                fixture.run(intent, &stop, || true, |_| panic!("protected action")),
                Outcome::Refused
            );
            assert_eq!(fixture.note(), Some("One Rust engine."));
        }
        assert_eq!(
            fixture.run(
                create,
                &stop,
                || true,
                |_| panic!("overwrote existing note")
            ),
            Outcome::Refused
        );
        assert_eq!(Intent::parse("create demo note and send it"), None);
        assert_eq!(Intent::parse(""), None);
    }

    #[test]
    fn stop_after_first_step_is_sticky_and_keeps_partial_state() {
        let mut fixture = Fixture::default();
        let stop = CancelHandle::default();
        let button = stop.clone();
        let outcome = fixture.run(
            Intent::Create,
            &stop,
            || true,
            |step| {
                assert_eq!(step, Step::NewNote);
                button.cancel();
            },
        );
        assert_eq!(outcome, Outcome::Cancelled);
        assert_eq!(fixture.note(), Some(""));
        let mut fresh = Fixture::default();
        assert_eq!(
            fresh.run(Intent::Create, &stop, || true, |_| panic!("replayed step")),
            Outcome::Cancelled
        );
        assert_eq!(fresh.note(), None);
    }
}
