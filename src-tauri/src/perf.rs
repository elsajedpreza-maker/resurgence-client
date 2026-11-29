//! Memory and CPU of the launcher and of the running game. Polled only while the page is open.

use serde::Serialize;
use std::collections::HashSet;
use std::sync::Mutex;
use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Default)]
pub struct GameState(pub Mutex<Option<u32>>);

pub struct PerfState(pub Mutex<System>);

impl PerfState {
    pub fn new() -> Self {
        PerfState(Mutex::new(System::new()))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Perf {
    pub launcher_mb: u64,
    pub game_running: bool,
    pub game_mb: Option<u64>,
    pub game_cpu: Option<f32>,
    pub game_secs: Option<u64>,
    pub total_mb: u64,
}

const MB: u64 = 1024 * 1024;

pub fn sample(sys: &mut System, game_pid: Option<u32>) -> Perf {
    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys.refresh_memory();
    let procs = sys.processes();

    // The launcher is its own process plus the web view processes it started.
    let me = Pid::from_u32(std::process::id());
    let mut family: HashSet<Pid> = HashSet::new();
    family.insert(me);
    loop {
        let before = family.len();
        for (pid, p) in procs {
            if let Some(parent) = p.parent() {
                if family.contains(&parent) {
                    family.insert(*pid);
                }
            }
        }
        if family.len() == before {
            break;
        }
    }
    let game = game_pid.map(Pid::from_u32).and_then(|g| procs.get(&g).map(|p| (g, p)));
    if let Some((g, _)) = &game {
        family.remove(g);
    }
    let launcher_bytes: u64 = family.iter().filter_map(|pid| procs.get(pid)).map(|p| p.memory()).sum();

    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f32;
    Perf {
        launcher_mb: launcher_bytes / MB,
        game_running: game.is_some(),
        game_mb: game.as_ref().map(|(_, p)| p.memory() / MB),
        game_cpu: game.as_ref().map(|(_, p)| p.cpu_usage() / cores),
        game_secs: game.as_ref().map(|(_, p)| p.run_time()),
        total_mb: sys.total_memory() / MB,
    }
}
