use super::Phase;
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleExW, GetProcAddress,
};

pub(super) static ENABLED: LazyLock<bool> = LazyLock::new(|| {
    std::env::var_os("MANDYMENU_SDK_CHECKPOINT").is_some_and(|value| value == "1")
});

const POLL_INTERVAL: Duration = Duration::from_millis(150);
const MODULE_NAME: &str = "police_mission_bridge.dll";

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct BridgeStatus {
    abi_version: u32,
    state: u32,
    request_id: u64,
    mission_id: u32,
    sdk_error: i32,
    available: u32,
    running: u32,
    online: u32,
    reserved: u32,
}

const STATUS_SIZE: u32 = std::mem::size_of::<BridgeStatus>() as u32;
const _: () = assert!(STATUS_SIZE == 40);

type StatusCall = unsafe extern "C" fn(*mut BridgeStatus, u32) -> i32;
type SubmitCall = unsafe extern "C" fn(u64) -> i32;
type ResultCall = unsafe extern "C" fn(u64, *mut BridgeStatus, u32) -> i32;

/// 保留一次已加载模块的引用。查找和释放均限定当前进程，不主动加载模块。
struct Module(HMODULE);

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: 每个非空句柄由同一次 GetModuleHandleExW 的引用获取。
        unsafe { FreeLibrary(self.0) };
    }
}

fn expected_module_path() -> Option<PathBuf> {
    Some(
        crate::start::darner_mods_root()?
            .join("modsdk")
            .join("mods")
            .join("police_mission_bridge")
            .join(MODULE_NAME),
    )
}

fn module_path(module: HMODULE) -> Option<PathBuf> {
    let mut buffer = vec![0u16; 32768];
    // SAFETY: 缓冲区有独立的可写空间，句柄的引用由调用方在此期间持有。
    let len =
        unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if len == 0 || len >= buffer.len() {
        return None;
    }
    Some(PathBuf::from(OsString::from_wide(&buffer[..len])))
}

fn same_path(actual: &Path, expected: &Path) -> bool {
    match (actual.canonicalize(), expected.canonicalize()) {
        (Ok(actual), Ok(expected)) => {
            actual == expected
                || actual
                    .to_str()
                    .zip(expected.to_str())
                    .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
        }
        _ => false,
    }
}

impl Module {
    fn loaded(expected: &Path) -> Option<Self> {
        let name: Vec<u16> = expected.as_os_str().encode_wide().chain([0]).collect();
        let mut handle = std::ptr::null_mut();
        // SAFETY: GetModuleHandleExW 只取得已加载模块的引用，不加载 DLL。
        if unsafe { GetModuleHandleExW(0, name.as_ptr(), &mut handle) } == 0 || handle.is_null() {
            return None;
        }
        let module = Self(handle);
        same_path(&module_path(handle)?, expected).then_some(module)
    }
}

struct Bridge {
    _module: Module,
    status: StatusCall,
    submit: SubmitCall,
    result: ResultCall,
}

impl Bridge {
    fn open() -> Option<Self> {
        let module = Module::loaded(&expected_module_path()?)?;
        // SAFETY: 已核验模块的完整路径，三个导出仅按双方约定的 V1 ABI 使用。
        // 模块保护引用与函数指针始终一起存活。
        unsafe {
            let status =
                GetProcAddress(module.0, c"police_mission_bridge_status_v1".as_ptr().cast())?;
            let submit =
                GetProcAddress(module.0, c"police_mission_bridge_submit_v1".as_ptr().cast())?;
            let result =
                GetProcAddress(module.0, c"police_mission_bridge_result_v1".as_ptr().cast())?;
            Some(Self {
                _module: module,
                status: std::mem::transmute::<unsafe extern "system" fn() -> isize, StatusCall>(
                    status,
                ),
                submit: std::mem::transmute::<unsafe extern "system" fn() -> isize, SubmitCall>(
                    submit,
                ),
                result: std::mem::transmute::<unsafe extern "system" fn() -> isize, ResultCall>(
                    result,
                ),
            })
        }
    }

    fn status(&self) -> Option<BridgeStatus> {
        let mut snapshot = BridgeStatus::default();
        // SAFETY: 指向 40 字节的可写 V1 结构，生存期覆盖调用。
        let code = unsafe { (self.status)(&mut snapshot, STATUS_SIZE) };
        (code == 0 && snapshot.abi_version == 1).then_some(snapshot)
    }

    fn submit(&self, id: u64) -> i32 {
        // SAFETY: 这是用户触发的单次公开 IPC 请求，其执行由 SDK 自行调度。
        unsafe { (self.submit)(id) }
    }

    fn result(&self, id: u64) -> Option<(i32, BridgeStatus)> {
        let mut snapshot = BridgeStatus::default();
        // SAFETY: 指向 40 字节的可写 V1 结构，生存期覆盖调用。
        let code = unsafe { (self.result)(id, &mut snapshot, STATUS_SIZE) };
        ((code == 0 || code == 1) && snapshot.abi_version == 1 && snapshot.request_id == id)
            .then_some((code, snapshot))
    }
}

fn status_phase(status: BridgeStatus) -> Phase {
    if status.online == 0 {
        Phase::Unsupported
    } else if matches!(status.state, 2 | 3) {
        Phase::Pending
    } else {
        // 空闲时的任务字段是上一次回执。实际任务由 SDK 在用户提交后检查。
        Phase::Ready
    }
}

fn result_phase(status: BridgeStatus) -> Phase {
    match status.state {
        4 => Phase::Submitted,
        5 => Phase::NoSkip,
        6 => Phase::Unsupported,
        7 => Phase::Waiting,
        _ => Phase::Unconfirmed,
    }
}

fn next_request_id(last_local: u64, last_remote: u64) -> Option<u64> {
    last_local.max(last_remote).checked_add(1)
}

pub(super) struct SdkCheckpoint {
    last_id: u64,
    pending: Option<u64>,
    next_poll: Option<Instant>,
    phase: Phase,
}

impl SdkCheckpoint {
    pub(super) const fn new() -> Self {
        Self {
            last_id: 0,
            pending: None,
            next_poll: None,
            phase: Phase::Checking,
        }
    }

    fn observe(&mut self, status: BridgeStatus) {
        self.phase = status_phase(status);
    }

    /// 只在用户手动请求时分配一个新编号并调用 submit。
    pub(super) fn request(&mut self) -> Phase {
        if self.pending.is_some() {
            return Phase::Pending;
        }
        let Some(bridge) = Bridge::open() else {
            self.phase = Phase::Unsupported;
            return self.phase;
        };
        let Some(status) = bridge.status() else {
            self.phase = Phase::Unsupported;
            return self.phase;
        };
        self.observe(status);
        if self.phase != Phase::Ready {
            return self.phase;
        }
        let Some(id) = next_request_id(self.last_id, status.request_id) else {
            return Phase::Unconfirmed;
        };
        self.last_id = id;
        let code = bridge.submit(id);
        tracing::info!(
            request_id = id,
            result = code,
            "mandymenu: SDK checkpoint submit"
        );
        self.next_poll = None;
        match code {
            0 | 1 => {
                self.pending = Some(id);
                self.phase = Phase::Pending;
            }
            -1 => {
                self.phase = Phase::Unsupported;
            }
            -2 => {
                self.phase = Phase::Pending;
            }
            _ => return Phase::Unconfirmed,
        }
        self.phase
    }

    /// 读取已经排队的请求和 SDK 状态。没有任何自动提交或重试。
    pub(super) fn refresh(&mut self, watch: bool, now: Instant) -> (Phase, Option<Phase>) {
        if !watch && self.pending.is_none() {
            self.next_poll = None;
            return (Phase::Waiting, None);
        }
        if self.next_poll.is_some_and(|due| now < due) {
            return (self.phase, None);
        }
        self.next_poll = Some(now + POLL_INTERVAL);
        let Some(bridge) = Bridge::open() else {
            self.phase = Phase::Unsupported;
            return (self.phase, self.pending.take().map(|_| Phase::Unconfirmed));
        };
        let mut notice = None;
        if let Some(id) = self.pending {
            match bridge.result(id) {
                Some((1, _)) => {
                    self.phase = Phase::Pending;
                    return (self.phase, None);
                }
                Some((0, result)) => {
                    tracing::info!(
                        request_id = id,
                        state = result.state,
                        mission_id = result.mission_id,
                        sdk_error = result.sdk_error,
                        "mandymenu: SDK checkpoint receipt"
                    );
                    notice = Some(result_phase(result));
                    self.pending = None;
                }
                _ => {
                    notice = Some(Phase::Unconfirmed);
                    self.pending = None;
                }
            }
        }
        if let Some(status) = bridge.status() {
            self.observe(status);
        } else {
            self.phase = Phase::Unsupported;
        }
        (self.phase, notice)
    }

    pub(super) fn display(&self) -> Phase {
        self.phase
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready() -> BridgeStatus {
        BridgeStatus {
            abi_version: 1,
            state: 1,
            mission_id: 42,
            online: 1,
            available: 1,
            running: 1,
            ..BridgeStatus::default()
        }
    }

    #[test]
    fn sdk_status_only_requires_online_idle_and_uses_fresh_task_on_submit() {
        assert_eq!(status_phase(ready()), Phase::Ready);
        assert_eq!(
            status_phase(BridgeStatus {
                online: 0,
                ..ready()
            }),
            Phase::Unsupported
        );
        assert_eq!(
            status_phase(BridgeStatus {
                online: 1,
                state: 1,
                ..BridgeStatus::default()
            }),
            Phase::Ready
        );
        assert_eq!(
            status_phase(BridgeStatus {
                available: 0,
                ..ready()
            }),
            Phase::Ready
        );
        assert_eq!(
            status_phase(BridgeStatus {
                running: 0,
                ..ready()
            }),
            Phase::Ready
        );
        assert_eq!(
            status_phase(BridgeStatus {
                mission_id: 0,
                ..ready()
            }),
            Phase::Ready
        );
        for state in [2, 3] {
            assert_eq!(
                status_phase(BridgeStatus { state, ..ready() }),
                Phase::Pending
            );
        }
    }

    #[test]
    fn sdk_receipt_is_never_a_confirmed_checkpoint_advance() {
        assert_eq!(
            result_phase(BridgeStatus {
                state: 4,
                ..ready()
            }),
            Phase::Submitted
        );
        assert_eq!(
            result_phase(BridgeStatus {
                state: 5,
                ..ready()
            }),
            Phase::NoSkip
        );
        assert_eq!(
            result_phase(BridgeStatus {
                state: 6,
                ..ready()
            }),
            Phase::Unsupported
        );
        assert_eq!(
            result_phase(BridgeStatus {
                state: 7,
                ..ready()
            }),
            Phase::Waiting
        );
        for state in [0, 1, 2, 3, 8, 9, 10] {
            assert_eq!(
                result_phase(BridgeStatus { state, ..ready() }),
                Phase::Unconfirmed
            );
        }
    }

    #[test]
    fn sdk_request_id_is_positive_monotonic_and_never_wraps() {
        assert_eq!(next_request_id(0, 0), Some(1));
        assert_eq!(next_request_id(2, 10), Some(11));
        assert_eq!(next_request_id(10, 2), Some(11));
        assert_eq!(next_request_id(10, 10), Some(11));
        assert_eq!(next_request_id(u64::MAX, 42), None);
        assert_eq!(next_request_id(42, u64::MAX), None);
    }

    #[test]
    fn sdk_pending_user_request_cannot_submit_again() {
        let mut checkpoint = SdkCheckpoint::new();
        checkpoint.pending = Some(8);
        checkpoint.last_id = 8;
        assert_eq!(checkpoint.request(), Phase::Pending);
        assert_eq!(checkpoint.pending, Some(8));
        assert_eq!(checkpoint.last_id, 8);
    }
}
