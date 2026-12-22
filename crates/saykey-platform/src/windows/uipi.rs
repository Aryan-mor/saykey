//! Integrity levels: Windows blocks synthetic input into a process above ours (UIPI).

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
    TokenIntegrityLevel,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};

fn integrity_of(process: HANDLE) -> Option<u32> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(process, TOKEN_QUERY, &raw mut token).ok()?;
        let mut len = 0u32;
        let _ = GetTokenInformation(token, TokenIntegrityLevel, None, 0, &raw mut len);
        // u64 words keep the buffer aligned for TOKEN_MANDATORY_LABEL.
        let mut buf = vec![0u64; (len as usize).div_ceil(8)];
        let read = GetTokenInformation(
            token,
            TokenIntegrityLevel,
            Some(buf.as_mut_ptr().cast()),
            len,
            &raw mut len,
        );
        let _ = CloseHandle(token);
        read.ok()?;
        let label = &*buf.as_ptr().cast::<TOKEN_MANDATORY_LABEL>();
        let sid = label.Label.Sid;
        let count = *GetSidSubAuthorityCount(sid);
        Some(*GetSidSubAuthority(sid, u32::from(count.checked_sub(1)?)))
    }
}

/// This process's integrity level (0x2000 medium, 0x3000 high).
pub fn own_level() -> Option<u32> {
    integrity_of(unsafe { GetCurrentProcess() })
}

fn level_of(pid: u32) -> Option<u32> {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let level = integrity_of(process);
    let _ = unsafe { CloseHandle(process) };
    level
}

/// Whether `pid` runs at a higher integrity level than Saykey, so input into it would be dropped.
pub fn is_above_us(pid: u32) -> bool {
    matches!((level_of(pid), own_level()), (Some(t), Some(o)) if t > o)
}

/// Whether synthetic input certainly reaches `pid`; false when Windows will not tell its level.
pub(super) fn is_within_reach(pid: u32) -> bool {
    matches!((level_of(pid), own_level()), (Some(t), Some(o)) if t <= o)
}
