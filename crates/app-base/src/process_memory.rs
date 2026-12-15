//! How much memory this program holds, for the diagnostics log. Two numbers matter: what the
//! program has committed (it only goes down when memory is freed, so a climb means a leak) and
//! what is in RAM now (what Task Manager shows, which Windows trims for an idle window).

const MEGABYTE: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryUse {
    pub committed_mb: u64,
    pub in_ram_mb: u64,
}

#[cfg(windows)]
pub fn current() -> Option<MemoryUse> {
    use windows::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;

    let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    counters.cb = size;
    // SAFETY: the counters are a live local of the size announced in `cb`; the extended struct
    // begins with the plain one, as the API documents.
    unsafe {
        GetProcessMemoryInfo(
            GetCurrentProcess(),
            (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(),
            size,
        )
    }
    .ok()?;
    Some(MemoryUse {
        committed_mb: counters.PrivateUsage as u64 / MEGABYTE,
        in_ram_mb: counters.WorkingSetSize as u64 / MEGABYTE,
    })
}

#[cfg(not(windows))]
pub fn current() -> Option<MemoryUse> {
    None
}

/// The line written to the diagnostics log.
pub fn report_line(usage: MemoryUse) -> String {
    format!(
        "memory: {} MB committed, {} MB in RAM",
        usage.committed_mb, usage.in_ram_mb
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_names_both_numbers() {
        let line = report_line(MemoryUse {
            committed_mb: 731,
            in_ram_mb: 224,
        });
        assert_eq!(line, "memory: 731 MB committed, 224 MB in RAM");
    }

    #[cfg(windows)]
    #[test]
    fn this_process_holds_some_memory() {
        let usage = current().expect("memory use");
        assert!(usage.committed_mb > 0);
        assert!(usage.in_ram_mb > 0);
    }
}
