#![forbid(unsafe_code)]

//! Native-only developer smoke; no input, IPC, browser, or real vault.

use std::{
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use latchwell_vault_core::{store::VaultStore, VaultGeneration, VaultSession};

const PASSPHRASE: &str = "public synthetic Latchwell demo fixture";
const FIXTURE: &[u8] = b"fictional test record";

#[derive(Clone, Copy)]
enum Action {
    OpenFixture,
    Lock,
    CheckFixture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Locked,
    FixtureVerified,
    Failed,
}

type Request = (Action, Sender<State>);

struct Owner {
    requests: Option<Sender<Request>>,
    worker: Option<JoinHandle<()>>,
}

impl Owner {
    fn start(store: VaultStore, max_open: Duration) -> (Self, Receiver<()>) {
        let (requests, input) = mpsc::channel();
        let (expired, expiry_signal) = mpsc::channel();
        let worker =
            thread::spawn(move || work(VaultSession::new(store), input, max_open, expired));
        (
            Self {
                requests: Some(requests),
                worker: Some(worker),
            },
            expiry_signal,
        )
    }

    fn ask(&self, action: Action) -> Result<State, &'static str> {
        let (reply, response) = mpsc::channel();
        self.requests
            .as_ref()
            .ok_or("Synthetic worker already stopped")?
            .send((action, reply))
            .map_err(|_| "Synthetic worker unavailable")?;
        response
            .recv_timeout(Duration::from_secs(20))
            .map_err(|_| "Synthetic worker did not respond")
    }

    fn stop(&mut self) -> Result<(), &'static str> {
        drop(self.requests.take());
        if let Some(worker) = self.worker.take() {
            worker.join().map_err(|_| "Synthetic worker failed")?;
        }
        Ok(())
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

fn work(
    mut session: VaultSession,
    input: Receiver<Request>,
    max_open: Duration,
    expired: Sender<()>,
) {
    let mut deadline: Option<Instant> = None;
    loop {
        if deadline.is_some_and(|at| Instant::now() >= at) {
            session.lock();
            deadline = None;
            let _ = expired.send(());
        }
        let request = match deadline {
            Some(at) => input.recv_timeout(at.saturating_duration_since(Instant::now())),
            None => input.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        let (action, reply) = match request {
            Ok(value) => value,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        };
        // Never service a queued read past the absolute deadline.
        if deadline.is_some_and(|at| Instant::now() >= at) {
            session.lock();
            deadline = None;
            let _ = expired.send(());
        }
        let state = match action {
            Action::OpenFixture => {
                deadline = None;
                if session
                    .unlock(PASSPHRASE, VaultGeneration::Current)
                    .is_err()
                {
                    State::Failed
                } else {
                    deadline = Some(Instant::now() + max_open);
                    fixture_state(&mut session)
                }
            }
            Action::Lock => {
                session.lock();
                deadline = None;
                State::Locked
            }
            Action::CheckFixture => fixture_state(&mut session),
        };
        let _ = reply.send(state);
    }
    session.lock();
}

fn fixture_state(session: &mut VaultSession) -> State {
    match session.with_payload(|bytes| bytes == FIXTURE) {
        Ok(true) => State::FixtureVerified,
        Ok(false) => {
            session.lock();
            State::Failed
        }
        Err(_) => State::Locked,
    }
}

fn check(owner: &Owner, action: Action, expected: State) -> Result<(), &'static str> {
    if owner.ask(action)? == expected {
        Ok(())
    } else {
        Err("Unexpected synthetic lifecycle state")
    }
}

fn main() -> Result<(), &'static str> {
    // A fresh application-created directory in OS temp, never the desktop's
    // app data, working directory, an environment-provided vault, or user input.
    let sandbox = tempfile::Builder::new()
        .prefix("latchwell-native-fixture-")
        .tempdir()
        .map_err(|_| "Could not create synthetic workspace")?;
    let store = VaultStore::in_directory(sandbox.path())
        .map_err(|_| "Could not open synthetic workspace")?;
    store
        .create(PASSPHRASE, FIXTURE)
        .map_err(|_| "Could not seed encrypted synthetic fixture")?;

    let max_open = Duration::from_millis(250);
    let (mut owner, expiry_signal) = Owner::start(store, max_open);
    check(&owner, Action::CheckFixture, State::Locked)?;
    check(&owner, Action::OpenFixture, State::FixtureVerified)?;
    check(&owner, Action::Lock, State::Locked)?;
    check(&owner, Action::CheckFixture, State::Locked)?;
    while expiry_signal.try_recv().is_ok() {}
    check(&owner, Action::OpenFixture, State::FixtureVerified)?;
    expiry_signal
        .recv_timeout(Duration::from_secs(10))
        .map_err(|_| "Synthetic session did not expire while idle")?;
    check(&owner, Action::CheckFixture, State::Locked)?;

    check(&owner, Action::OpenFixture, State::FixtureVerified)?;
    owner.stop()?;
    sandbox
        .close()
        .map_err(|_| "Could not remove synthetic workspace")?;
    println!("Native synthetic lifecycle passed: open, lock, expire, shutdown, cleanup.");
    Ok(())
}
