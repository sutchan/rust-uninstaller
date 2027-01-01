// crates/uninstaller-platform/src/capabilities/probe.rs v0.1.0
//! 单项 Win32 能力探测（ADR-010：以实际调用成功为准，不做版本号字符串比较）。

use std::ffi::c_void;

use windows::Management::Deployment::PackageManager;
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::ApplicationInstallationAndServicing::MsiEnumProductsW;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::System::Diagnostics::Etw::{
    ControlTraceW, StartTraceW, CONTROLTRACE_HANDLE, EVENT_TRACE_CONTROL_STOP,
    EVENT_TRACE_PROPERTIES, EVENT_TRACE_REAL_TIME_MODE,
};
use windows::Win32::System::JobObjects::{
    CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::RestartManager::{RmEndSession, RmStartSession};
use windows::Win32::System::TaskScheduler::{ITaskService, TaskScheduler};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::System::Variant::VARIANT;
use windows_core::{GUID, HSTRING, PCSTR, PCWSTR, PWSTR};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY};
use winreg::RegKey;

use crate::win::to_wide;

/// 卸载键可读探测。
#[must_use]
pub fn registry_uninstall_readable() -> bool {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            KEY_READ | KEY_WOW64_64KEY,
        )
        .is_ok()
}

/// MSI 产品枚举探测：首次调用返回 `ERROR_SUCCESS` 或 `ERROR_NO_MORE_ITEMS` 即可用。
#[must_use]
pub fn msi_enumeration_available() -> bool {
    let mut buf = [0u16; 40];
    // SAFETY: buf 为 40 元素可写 UTF-16 缓冲区，供 MsiEnumProductsW 写入 GUID
    let status = unsafe { MsiEnumProductsW(0, PWSTR::from_raw(buf.as_mut_ptr())) };
    status == 0 || status == 259
}

/// Store `PackageManager` 激活探测（Win7 无此 ActivationFactory）。
#[must_use]
pub fn store_activation_available() -> bool {
    PackageManager::new().is_ok()
}

/// `StartupApproved` 键存在性探测（Win8+ 机制）。
#[must_use]
pub fn startup_approved_key_exists() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            KEY_READ,
        )
        .is_ok()
}

/// ETW 实时会话探测：用唯一名称短暂 `StartTraceW` 后立即 `ControlTraceW(STOP)`。
#[must_use]
pub fn etw_start_trace_available() -> (bool, bool) {
    let name = format!("ru-cap-probe-{}", std::process::id());
    let name_wide = to_wide(&name);
    let header_units = std::mem::size_of::<EVENT_TRACE_PROPERTIES>() / 2;
    let mut buffer = vec![0u16; header_units + name_wide.len()];
    buffer[header_units..].copy_from_slice(&name_wide);
    let props = buffer.as_mut_ptr().cast::<EVENT_TRACE_PROPERTIES>();
    // SAFETY: buffer 前部为 EVENT_TRACE_PROPERTIES 大小，后部紧跟 NUL 结尾会话名
    unsafe {
        (*props).Wnode.BufferSize = u32::try_from(buffer.len() * 2).unwrap_or(0);
        (*props).Wnode.Guid = GUID::zeroed();
        (*props).LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
        (*props).LoggerNameOffset = u32::try_from(header_units * 2).unwrap_or(0);
    }
    let mut handle = CONTROLTRACE_HANDLE::default();
    // SAFETY: handle 与 props 均为可写输出，会话名与 LoggerNameOffset 匹配
    let status = unsafe { StartTraceW(&mut handle, PCWSTR::from_raw(name_wide.as_ptr()), props) };
    if status != ERROR_SUCCESS {
        return (false, false);
    }
    // SAFETY: 刚才由本函数成功启动的会话，立即停止避免残留
    let _ = unsafe {
        ControlTraceW(
            handle,
            PCWSTR::from_raw(name_wide.as_ptr()),
            props,
            EVENT_TRACE_CONTROL_STOP,
        )
    };
    (true, true)
}

/// 任务计划 COM 可连接探测。
#[must_use]
pub fn task_scheduler_connectable() -> bool {
    // SAFETY: CoInitializeEx 为 COM 初始化；RPC_E_CHANGED_MODE 表示已初始化，可复用
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    // SAFETY: TaskScheduler 是 CLSID，None 表示无聚合，CLSCTX_LOCAL_SERVER 为本地服务
    let svc: windows_core::Result<ITaskService> =
        unsafe { CoCreateInstance(&TaskScheduler, None, CLSCTX_LOCAL_SERVER) };
    let empty = VARIANT::default();
    // SAFETY: svc 为刚创建成功的 ITaskService 接口指针，四个 VARIANT 均为空参数
    svc.and_then(|s| unsafe { s.Connect(&empty, &empty, &empty, &empty) })
        .is_ok()
}

/// Restart Manager 会话探测（Vista+）。
#[must_use]
pub fn restart_manager_session_available() -> bool {
    // CCH_RM_SESSION_KEY = 32：RmStartSession 写入 32 字符会话键 + NUL，缓冲必须留足 33 个 u16
    const CCH_RM_SESSION_KEY: usize = 32;
    let mut key = [0u16; CCH_RM_SESSION_KEY + 1];
    let mut handle = 0u32;
    // SAFETY: key 为 33 元素可写 UTF-16 缓冲区（CCH_RM_SESSION_KEY+1），handle 输出有效
    let status = unsafe { RmStartSession(&mut handle, None, PWSTR::from_raw(key.as_mut_ptr())) };
    if status != ERROR_SUCCESS {
        return false;
    }
    // SAFETY: handle 由刚成功的 RmStartSession 返回
    let _ = unsafe { RmEndSession(handle) };
    true
}

/// Job Object 与 `KILL_ON_JOB_CLOSE` 探测（嵌套能力在执行期复核）。
#[must_use]
pub fn job_object_available() -> bool {
    // SAFETY: 无安全属性、无名称，创建匿名 Job Object
    let Ok(job) = (unsafe { CreateJobObjectW(None, PCWSTR::null()) }) else {
        return false;
    };
    let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: info 与 JOBOBJECT_EXTENDED_LIMIT_INFORMATION 大小一致
    let ok = unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
            u32::try_from(std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>()).unwrap_or(0),
        )
    };
    // SAFETY: job 由本函数创建且尚未关闭
    let _ = unsafe { CloseHandle(job) };
    ok.is_ok()
}

/// `GetDpiForWindow` 导出存在性探测（Win10+，避免 Win7 加载期缺导出）。
#[must_use]
pub fn per_monitor_dpi_export_present() -> bool {
    let dll = HSTRING::from("user32.dll");
    // SAFETY: user32.dll 为系统 DLL，GetModuleHandleW 不增加引用计数
    let Ok(module) = (unsafe { GetModuleHandleW(&dll) }) else {
        return false;
    };
    let name = PCSTR::from_raw(c"GetDpiForWindow".as_ptr().cast::<u8>());
    // SAFETY: module 为已加载模块句柄，name 为 NUL 结尾 ASCII 导出名
    unsafe { GetProcAddress(module, name) }.is_some()
}

/// 当前进程是否已提权（TokenElevation）。
#[must_use]
pub fn current_process_elevated() -> bool {
    let mut token = HANDLE::default();
    // SAFETY: GetCurrentProcess 返回当前进程的伪句柄，无需关闭
    let process = unsafe { GetCurrentProcess() };
    // SAFETY: process 为伪句柄，token 为可写输出
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) }.is_err() {
        return false;
    }
    let mut elevation = TOKEN_ELEVATION::default();
    let mut returned = 0u32;
    // SAFETY: elevation 与 TOKEN_ELEVATION 大小一致，returned 为可写输出
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast::<c_void>()),
            u32::try_from(std::mem::size_of::<TOKEN_ELEVATION>()).unwrap_or(0),
            &mut returned,
        )
    };
    // SAFETY: token 由 OpenProcessToken 打开且尚未关闭
    let _ = unsafe { CloseHandle(token) };
    ok.is_ok() && elevation.TokenIsElevated != 0
}
