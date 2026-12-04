#![cfg(target_os = "windows")]

use quick_rec_lib::platform::{self, SingleInstanceCommand};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[test]
fn named_pipe_round_trips_all_commands() {
    // Isolate from any running instance that owns the default pipe name.
    std::env::set_var(
        "QUICK_REC_PIPE_NAME",
        format!(r"\\.\pipe\quick-rec-test-{}", std::process::id()),
    );

    let (tx, rx) = mpsc::channel();
    platform::start_single_instance_listener(move |cmd| {
        let _ = tx.send(cmd);
    })
    .expect("start single-instance listener");

    for expected in [
        SingleInstanceCommand::Show,
        SingleInstanceCommand::Toggle,
        SingleInstanceCommand::ToggleFullscreen,
    ] {
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut sent = false;
        while Instant::now() < deadline {
            if platform::try_send_single_instance_command(expected) {
                sent = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(sent, "pipe did not accept {:?}", expected);

        let got = rx
            .recv_timeout(Duration::from_secs(3))
            .unwrap_or_else(|_| panic!("command {:?} was not received", expected));
        assert_eq!(got, expected);
    }
}
