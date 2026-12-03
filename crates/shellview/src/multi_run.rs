//! Run one command on several machines: the danger check of the review and
//! the result of each machine. Nothing is sent before the review.

use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::Semaphore;
use tokio::task::JoinSet;

/// Machines that run at once in parallel; the others wait in line.
pub const MAX_PARALLEL: usize = 8;
/// A machine that has not answered after this long fails.
pub const TIMEOUT: Duration = Duration::from_secs(120);

/// Words that stop a service, erase data or restart the machine.
const DANGER: &[&str] = &["sudo", "rm", "reboot", "shutdown", "halt", "poweroff", "dd"];
const SYSTEMCTL_DANGER: &[&str] = &["restart", "stop", "reboot", "poweroff"];

fn separates(c: char) -> bool {
    c.is_whitespace() || matches!(c, ';' | '&' | '|' | '(')
}

/// The dangerous words of `command`, in order and once each: a word of
/// `DANGER` or `mkfs`/`mkfs.x` standing alone as a command or argument, and
/// `systemctl restart`, `stop`, `reboot` or `poweroff`.
pub fn danger_words(command: &str) -> Vec<String> {
    let mut found: Vec<(usize, String)> = Vec::new();
    for (start, _) in command.char_indices() {
        let at_word = start == 0 || command[..start].chars().next_back().is_some_and(separates);
        if !at_word {
            continue;
        }
        let word = command[start..].split(char::is_whitespace).next().unwrap_or("");
        let mkfs = word == "mkfs"
            || word
                .strip_prefix("mkfs.")
                .is_some_and(|fs| !fs.is_empty() && fs.chars().all(|c| c.is_alphanumeric() || c == '_'));
        if DANGER.contains(&word) || mkfs {
            found.push((start, word.to_string()));
        }
    }
    for (start, _) in command.match_indices("systemctl") {
        let rest = &command[start + "systemctl".len()..];
        let verb = rest.trim_start();
        if verb.len() == rest.len() {
            continue;
        }
        let name: String = verb.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        if SYSTEMCTL_DANGER.contains(&name.as_str()) {
            let end = command.len() - verb.len() + name.len();
            found.push((start, command[start..end].to_string()));
        }
    }
    found.sort_by_key(|(start, _)| *start);
    let mut words: Vec<String> = Vec::new();
    for (_, word) in found {
        if !words.contains(&word) {
            words.push(word);
        }
    }
    words
}

/// `sudo` followed by a space: the review asks for its password.
pub fn has_sudo(command: &str) -> bool {
    command.char_indices().any(|(start, _)| {
        let at_word = start == 0 || command[..start].chars().next_back().is_some_and(separates);
        at_word
            && command[start..].strip_prefix("sudo").is_some_and(|rest| rest.starts_with(char::is_whitespace))
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// One machine at a time, in the order of the list.
    Serial,
    /// All at once, up to `limit`; a failure stops none of the others.
    Parallel,
}

#[derive(Debug, Clone, Copy)]
pub struct Plan {
    pub order: Order,
    pub stop_on_fail: bool,
    pub limit: usize,
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The command ended with this status, or without one.
    Exit(Option<u32>),
    /// The login did not happen; the text says why.
    Connect,
    Timeout,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunState {
    Waiting,
    Running,
    Ok,
    Failed(Failure),
    /// Not run: an earlier machine failed with "stop on the first failure".
    Skipped,
}

/// One line of the result.
#[derive(Debug, Clone)]
pub struct MachineRun {
    pub id: String,
    pub name: String,
    pub host: String,
    pub state: RunState,
    pub elapsed: Duration,
    pub output: String,
    pub open: bool,
}

impl MachineRun {
    pub fn new(id: &str, name: &str, host: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            host: host.to_string(),
            state: RunState::Waiting,
            elapsed: Duration::ZERO,
            output: String::new(),
            open: false,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new(&self.id, &self.name, &self.host);
    }

    pub fn busy(&self) -> bool {
        matches!(self.state, RunState::Waiting | RunState::Running)
    }

    pub fn failed(&self) -> bool {
        matches!(self.state, RunState::Failed(_))
    }
}

/// What one machine gave: the result of the command, or why the login failed.
pub type Outcome = Result<shellview_ssh::Exec, String>;

pub type Runs = Arc<Mutex<Vec<MachineRun>>>;

/// Runs `exec` for the lines at `picked` of `runs` and writes each result
/// in its line as it comes; `changed` is called after every change.
pub async fn run_batch<E, F, C>(runs: Runs, picked: Vec<usize>, plan: Plan, exec: E, changed: C)
where
    E: Fn(usize) -> F + Send + Sync + 'static,
    F: Future<Output = Outcome> + Send + 'static,
    C: Fn() + Send + Sync + 'static,
{
    let exec = Arc::new(exec);
    let changed = Arc::new(changed);
    match plan.order {
        Order::Serial => {
            let mut stop = false;
            for index in picked {
                if stop {
                    set(&runs, index, |run| run.state = RunState::Skipped);
                    changed();
                    continue;
                }
                run_one(&runs, index, plan.timeout, exec.as_ref(), changed.as_ref()).await;
                stop = plan.stop_on_fail && lock(&runs)[index].failed();
            }
        }
        Order::Parallel => {
            let gate = Arc::new(Semaphore::new(plan.limit.max(1)));
            let mut tasks = JoinSet::new();
            for index in picked {
                let (runs, gate, exec, changed) = (runs.clone(), gate.clone(), exec.clone(), changed.clone());
                tasks.spawn(async move {
                    let _permit = gate.acquire().await.expect("the gate is never closed");
                    run_one(&runs, index, plan.timeout, exec.as_ref(), changed.as_ref()).await;
                });
            }
            while tasks.join_next().await.is_some() {}
        }
    }
}

async fn run_one<E, F>(
    runs: &Runs,
    index: usize,
    timeout: Duration,
    exec: &E,
    changed: &(dyn Fn() + Send + Sync),
) where
    E: Fn(usize) -> F,
    F: Future<Output = Outcome>,
{
    set(runs, index, |run| run.state = RunState::Running);
    changed();
    let started = Instant::now();
    let outcome = tokio::time::timeout(timeout, exec(index)).await;
    let elapsed = started.elapsed();
    set(runs, index, |run| {
        run.elapsed = elapsed;
        (run.state, run.output) = match outcome {
            Ok(Ok(exec)) => {
                let output = String::from_utf8_lossy(&exec.output).into_owned();
                let state = match exec.code {
                    Some(0) => RunState::Ok,
                    code => RunState::Failed(Failure::Exit(code)),
                };
                (state, output)
            }
            Ok(Err(reason)) => (RunState::Failed(Failure::Connect), reason),
            Err(_) => (RunState::Failed(Failure::Timeout), String::new()),
        };
    });
    changed();
}

fn lock(runs: &Runs) -> std::sync::MutexGuard<'_, Vec<MachineRun>> {
    runs.lock().expect("runs lock poisoned")
}

fn set(runs: &Runs, index: usize, change: impl FnOnce(&mut MachineRun)) {
    if let Some(run) = lock(runs).get_mut(index) {
        change(run);
    }
}

/// "0,8 s" in Portuguese, "0.8 s" in English.
pub fn seconds(elapsed: Duration, comma: bool) -> String {
    let text = format!("{:.1} s", elapsed.as_secs_f32());
    if comma { text.replace('.', ",") } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn words(command: &str) -> Vec<String> {
        danger_words(command)
    }

    #[test]
    fn finds_the_dangerous_words_once_and_in_order() {
        assert_eq!(words("sudo systemctl restart nginx"), ["sudo", "systemctl restart"]);
        assert_eq!(words("rm -rf /tmp/x; rm y"), ["rm"]);
        assert_eq!(words("cd /; reboot"), ["reboot"]);
        assert_eq!(words("(shutdown -h now)"), ["shutdown"]);
        assert_eq!(words("mkfs.ext4 /dev/sdb1 && dd if=/dev/zero of=x"), ["mkfs.ext4", "dd"]);
        assert_eq!(words("true|halt"), ["halt"]);
        assert_eq!(words("systemctl  stop nginx"), ["systemctl  stop"]);
        assert_eq!(words("poweroff"), ["poweroff"]);
        // Like the mockup, a word is flagged even as an argument.
        assert_eq!(words("echo rm"), ["rm"]);
    }

    #[test]
    fn leaves_harmless_commands_alone() {
        for command in [
            "df -h /",
            "free -m",
            "uptime",
            "systemctl status nginx",
            "systemctl restarted",
            "ls -l rmdir",
            "rm;",
            "grep sudoers /etc/group",
            "cat format.dd",
            "mkfs.",
        ] {
            assert!(words(command).is_empty(), "{command}");
        }
    }

    #[test]
    fn sudo_needs_a_following_space() {
        assert!(has_sudo("sudo apt update"));
        assert!(has_sudo("cd /; sudo -n true"));
        assert!(!has_sudo("sudo"));
        assert!(!has_sudo("visudo -c"));
    }

    fn machines(count: usize) -> Runs {
        let runs = (0..count).map(|n| MachineRun::new(&format!("id{n}"), &format!("m{n}"), "h")).collect();
        Arc::new(Mutex::new(runs))
    }

    fn plan(order: Order, stop_on_fail: bool) -> Plan {
        Plan { order, stop_on_fail, limit: MAX_PARALLEL, timeout: Duration::from_secs(5) }
    }

    fn exited(code: u32, output: &str) -> Outcome {
        Ok(shellview_ssh::Exec { code: Some(code), output: output.as_bytes().to_vec() })
    }

    #[tokio::test]
    async fn each_machine_keeps_its_own_result() {
        let runs = machines(4);
        let exec = |index: usize| async move {
            match index {
                1 => Err("connect to host 192.0.2.2 port 22: Connection refused".to_string()),
                2 => exited(3, "no such file"),
                _ => exited(0, &format!("out {index}")),
            }
        };
        run_batch(runs.clone(), vec![0, 1, 2, 3], plan(Order::Parallel, false), exec, || {}).await;
        let runs = lock(&runs);
        assert_eq!(runs[0].state, RunState::Ok);
        assert_eq!(runs[0].output, "out 0");
        assert_eq!(runs[1].state, RunState::Failed(Failure::Connect));
        assert!(runs[1].output.contains("refused"));
        assert_eq!(runs[2].state, RunState::Failed(Failure::Exit(Some(3))));
        assert_eq!(runs[3].output, "out 3");
    }

    #[tokio::test]
    async fn serial_stops_at_the_first_failure_when_asked() {
        let exec = |index: usize| async move { if index == 1 { exited(1, "") } else { exited(0, "") } };
        let runs = machines(3);
        run_batch(runs.clone(), vec![0, 1, 2], plan(Order::Serial, true), exec, || {}).await;
        let states: Vec<_> = lock(&runs).iter().map(|run| run.state.clone()).collect();
        assert_eq!(states, [RunState::Ok, RunState::Failed(Failure::Exit(Some(1))), RunState::Skipped]);

        let runs = machines(3);
        run_batch(runs.clone(), vec![0, 1, 2], plan(Order::Serial, false), exec, || {}).await;
        assert_eq!(lock(&runs)[2].state, RunState::Ok);
    }

    #[tokio::test]
    async fn parallel_never_runs_more_than_the_limit() {
        let now = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let (in_exec, peak_in_exec) = (now.clone(), peak.clone());
        let exec = move |_| {
            let (now, peak) = (in_exec.clone(), peak_in_exec.clone());
            async move {
                let running = now.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(running, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(30)).await;
                now.fetch_sub(1, Ordering::SeqCst);
                exited(0, "")
            }
        };
        let runs = machines(7);
        let limited = Plan { limit: 3, ..plan(Order::Parallel, false) };
        run_batch(runs.clone(), (0..7).collect(), limited, exec, || {}).await;
        assert_eq!(peak.load(Ordering::SeqCst), 3);
        assert!(lock(&runs).iter().all(|run| run.state == RunState::Ok));
    }

    #[tokio::test]
    async fn a_machine_that_hangs_times_out_alone() {
        let exec = |index: usize| async move {
            if index == 0 {
                tokio::time::sleep(Duration::from_secs(10)).await;
            }
            exited(0, "")
        };
        let runs = machines(2);
        let short = Plan { timeout: Duration::from_millis(50), ..plan(Order::Parallel, false) };
        let started = Instant::now();
        run_batch(runs.clone(), vec![0, 1], short, exec, || {}).await;
        assert!(started.elapsed() < Duration::from_secs(2));
        let runs = lock(&runs);
        assert_eq!(runs[0].state, RunState::Failed(Failure::Timeout));
        assert!(runs[0].elapsed >= Duration::from_millis(50));
        assert_eq!(runs[1].state, RunState::Ok);
    }

    #[test]
    fn seconds_follow_the_language() {
        assert_eq!(seconds(Duration::from_millis(840), true), "0,8 s");
        assert_eq!(seconds(Duration::from_millis(840), false), "0.8 s");
    }

    /// Three OpenSSH containers, the third stopped. Ignored by default; to
    /// run:
    ///
    /// ```sh
    /// docker build -t shellview-sshd crates/shellview-ssh/tests/docker
    /// for n in 4 5 6; do docker run -d --name sv-multi-$n -p 127.0.0.1:222$n:22 shellview-sshd; done
    /// docker stop sv-multi-6
    /// cargo test -p shellview multi_run -- --ignored
    /// ```
    #[tokio::test]
    #[ignore = "needs three shellview-sshd containers"]
    async fn three_machines_one_down() {
        let keys = std::env::temp_dir().join(format!("shellview-multi-{}", std::process::id()));
        std::fs::create_dir_all(&keys).unwrap();
        let scratch = keys.clone();
        let key = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../shellview-ssh/tests/fixtures/keys/id_ed25519");
        let exec = move |index: usize| {
            let config = shellview_ssh::Config {
                port: 2224 + index as u16,
                use_agent: false,
                key_file: Some(key.clone()),
                known_hosts: keys.join("known_hosts"),
                ..shellview_ssh::Config::new("127.0.0.1", "ops").unwrap()
            };
            async move {
                let accept: shellview_ssh::HostKeyPrompt = Arc::new(|_| Box::pin(async { true }));
                let link =
                    shellview_ssh::Connection::open(&config, accept).await.map_err(|e| e.to_string())?;
                let result = link.exec("uptime; df -h / | tail -n 1", None).await.map_err(|e| e.to_string());
                link.close().await;
                result
            }
        };
        let runs = machines(3);
        run_batch(Arc::clone(&runs), vec![0, 1, 2], plan(Order::Parallel, false), exec, || {}).await;
        let runs = runs.lock().unwrap();
        for run in &runs[..2] {
            assert_eq!(run.state, RunState::Ok, "{}", run.output);
            assert!(run.output.contains("load average"), "{}", run.output);
        }
        assert_eq!(runs[2].state, RunState::Failed(Failure::Connect), "{}", runs[2].output);
        std::fs::remove_dir_all(scratch).unwrap();
    }
}
