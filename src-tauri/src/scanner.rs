use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use netstat2::{AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState, get_sockets_info};
use serde::Serialize;
use sysinfo::System;

/// Keeps sysinfo's previous CPU sample alive between UI refreshes.
pub struct ScannerState {
    system: Mutex<Option<System>>,
}

impl Default for ScannerState {
    fn default() -> Self {
        Self {
            system: Mutex::new(None),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub executable: Option<String>,
    pub parent_pid: Option<u32>,
    pub start_time: u64,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
    pub listening_ports: Vec<u16>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SocketEntry {
    pub protocol: String,
    pub local_address: String,
    pub local_port: u16,
    pub state: String,
    pub pid: Option<u32>,
    pub process_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSnapshot {
    pub sampled_at_unix_ms: u64,
    pub process_count: usize,
    pub socket_count: usize,
    pub processes: Vec<ProcessEntry>,
    pub sockets: Vec<SocketEntry>,
    pub warnings: Vec<String>,
}

pub fn collect_snapshot(state: &ScannerState) -> SystemSnapshot {
    let mut system_guard = state
        .system
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);

    if system_guard.is_none() {
        match System::new_all() {
            Ok(system) => *system_guard = Some(system),
            Err(error) => {
                return empty_snapshot(format!("Process scan failed: {error}"));
            }
        }
    }

    let Some(system) = system_guard.as_mut() else {
        return empty_snapshot("Process scanner state is unavailable.".to_string());
    };

    // Reuse the same System instance so CPU usage has a previous sample to compare.
    system.refresh_all();

    let mut warnings = Vec::new();
    let sockets = collect_sockets(&mut warnings);

    let mut ports_by_pid: HashMap<u32, BTreeSet<u16>> = HashMap::new();
    let mut process_names: HashMap<u32, String> = HashMap::new();

    for (pid, process) in system.processes() {
        process_names.insert(pid.as_u32(), process.name().to_string_lossy().into_owned());
    }

    let mut processes = system
        .processes()
        .iter()
        .map(|(pid, process)| {
            let pid = pid.as_u32();
            ProcessEntry {
                pid,
                name: process.name().to_string_lossy().into_owned(),
                executable: process
                    .exe()
                    .map(|path| path.to_string_lossy().into_owned()),
                parent_pid: process.parent().map(|parent| parent.as_u32()),
                start_time: process.start_time(),
                memory_bytes: process.memory(),
                cpu_percent: process.cpu_usage(),
                listening_ports: Vec::new(),
            }
        })
        .collect::<Vec<_>>();

    for socket in &sockets {
        if let Some(pid) = socket.pid {
            ports_by_pid
                .entry(pid)
                .or_default()
                .insert(socket.local_port);
        }
    }

    for process in &mut processes {
        if let Some(ports) = ports_by_pid.get(&process.pid) {
            process.listening_ports = ports.iter().copied().collect();
        }
    }

    processes.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.pid.cmp(&right.pid))
    });

    let unattributed = sockets.iter().filter(|socket| socket.pid.is_none()).count();
    if unattributed > 0 {
        warnings.push(format!(
            "{unattributed} socket record(s) were returned without an owning PID."
        ));
    }

    let process_count = processes.len();
    let socket_count = sockets.len();

    SystemSnapshot {
        sampled_at_unix_ms: now_ms(),
        process_count,
        socket_count,
        processes,
        sockets: sockets
            .into_iter()
            .map(|mut socket| {
                socket.process_name = socket.pid.and_then(|pid| process_names.get(&pid).cloned());
                socket
            })
            .collect(),
        warnings,
    }
}

fn collect_sockets(warnings: &mut Vec<String>) -> Vec<SocketEntry> {
    let address_families = AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6;
    let protocols = ProtocolFlags::TCP | ProtocolFlags::UDP;

    let records = match get_sockets_info(address_families, protocols) {
        Ok(records) => records,
        Err(error) => {
            warnings.push(format!("Socket scan failed: {error}"));
            return Vec::new();
        }
    };

    let mut sockets = Vec::new();

    for record in records {
        let (protocol, local_address, local_port, state) = match record.protocol_socket_info {
            ProtocolSocketInfo::Tcp(tcp) if tcp.state == TcpState::Listen => (
                "TCP",
                tcp.local_addr.to_string(),
                tcp.local_port,
                "LISTENING",
            ),
            ProtocolSocketInfo::Udp(udp) => {
                ("UDP", udp.local_addr.to_string(), udp.local_port, "BOUND")
            }
            ProtocolSocketInfo::Tcp(_) => continue,
        };

        if record.associated_pids.is_empty() {
            sockets.push(SocketEntry {
                protocol: protocol.to_string(),
                local_address,
                local_port,
                state: state.to_string(),
                pid: None,
                process_name: None,
            });
            continue;
        }

        for pid in record.associated_pids {
            sockets.push(SocketEntry {
                protocol: protocol.to_string(),
                local_address: local_address.clone(),
                local_port,
                state: state.to_string(),
                pid: Some(pid),
                process_name: None,
            });
        }
    }

    sockets.sort_by(|left, right| {
        left.protocol
            .cmp(&right.protocol)
            .then_with(|| left.local_port.cmp(&right.local_port))
            .then_with(|| left.local_address.cmp(&right.local_address))
            .then_with(|| left.pid.cmp(&right.pid))
    });

    sockets
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn empty_snapshot(warning: String) -> SystemSnapshot {
    SystemSnapshot {
        sampled_at_unix_ms: now_ms(),
        process_count: 0,
        socket_count: 0,
        processes: Vec::new(),
        sockets: Vec::new(),
        warnings: vec![warning],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_contains_a_timestamp_and_consistent_counts() {
        let state = ScannerState::default();
        let snapshot = collect_snapshot(&state);

        assert!(snapshot.sampled_at_unix_ms > 0);
        assert_eq!(snapshot.process_count, snapshot.processes.len());
        assert_eq!(snapshot.socket_count, snapshot.sockets.len());
    }

    #[test]
    fn process_ids_are_unique_in_a_snapshot() {
        let state = ScannerState::default();
        let snapshot = collect_snapshot(&state);
        let mut pids = snapshot
            .processes
            .iter()
            .map(|process| process.pid)
            .collect::<Vec<_>>();
        pids.sort_unstable();
        pids.dedup();

        assert_eq!(pids.len(), snapshot.processes.len());
    }

    #[test]
    fn scanner_reuses_its_system_instance_between_snapshots() {
        let state = ScannerState::default();
        let first = collect_snapshot(&state);
        let second = collect_snapshot(&state);

        assert!(second.sampled_at_unix_ms >= first.sampled_at_unix_ms);
        assert!(
            state
                .system
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .is_some()
        );
    }
}

