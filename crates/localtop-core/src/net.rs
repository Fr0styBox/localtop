use crate::model::{AgentKind, PortBinding, ProcessState};
use std::collections::HashSet;

/// Collect all listening TCP sockets via the native `listeners` crate (zero shellouts).
/// Results are deduplicated by `(protocol, local_addr, port, pid)` and sorted deterministically.
pub fn collect_ports() -> Vec<PortBinding> {
    let Ok(raw_listeners) = listeners::get_all() else {
        return Vec::new();
    };

    let mut seen: HashSet<(String, String, u16, u32)> = HashSet::new();
    let mut bindings = Vec::with_capacity(raw_listeners.len());

    for listener in raw_listeners {
        let protocol = "tcp".to_string();
        let ip = listener.socket.ip();
        let local_addr = ip.to_string();
        let port = listener.socket.port();
        let pid = listener.process.pid;
        let exposed = ip.is_unspecified();

        let key = (protocol.clone(), local_addr.clone(), port, pid);
        if !seen.insert(key) {
            continue;
        }

        bindings.push(PortBinding {
            port,
            local_addr,
            protocol,
            pid,
            process_name: listener.process.name,
            exposed,
            owner_state: ProcessState::Active,
            agent: AgentKind::Unknown,
        });
    }

    bindings.sort_by(|a, b| {
        a.port
            .cmp(&b.port)
            .then_with(|| a.protocol.cmp(&b.protocol))
            .then_with(|| a.local_addr.cmp(&b.local_addr))
            .then_with(|| a.pid.cmp(&b.pid))
    });

    bindings
}
