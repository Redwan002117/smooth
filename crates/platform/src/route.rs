//! The output of a single program. Windows has no documented way to set it, only what its own mixer uses, and that is called by
//! position: if Windows changes it, whoever calls it can crash. So the shell never does. A second copy of the program does it, says how
//! it went and ends. If that one falls, nothing else does.
use crate::Post;
use smooth_core::route::{heard, id, path, say};
use std::ffi::c_void;
use std::process::{Command, Stdio};
use std::time::Duration;
use windows::core::*;
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Diagnostics::Debug::*;
use windows::Win32::System::WinRT::RoGetActivationFactory;

/// The option that makes a copy of the program the helper.
pub const HELPER: &str = "--route";

/// Windows 11. A Windows that has neither this nor the one below is not asked.
#[interface("ab3d4648-e242-459f-b02f-541c70306324")]
unsafe trait IAudioPolicyConfig: IUnknown {
    // Of every WinRT interface.
    fn a1(&self) -> HRESULT;
    fn a2(&self) -> HRESULT;
    fn a3(&self) -> HRESULT;
    // Not needed.
    fn b1(&self) -> HRESULT;
    fn b2(&self) -> HRESULT;
    fn b3(&self) -> HRESULT;
    fn b4(&self) -> HRESULT;
    fn b5(&self) -> HRESULT;
    fn b6(&self) -> HRESULT;
    fn b7(&self) -> HRESULT;
    fn b8(&self) -> HRESULT;
    fn b9(&self) -> HRESULT;
    fn b10(&self) -> HRESULT;
    fn b11(&self) -> HRESULT;
    fn b12(&self) -> HRESULT;
    fn b13(&self) -> HRESULT;
    fn b14(&self) -> HRESULT;
    fn b15(&self) -> HRESULT;
    fn b16(&self) -> HRESULT;
    fn b17(&self) -> HRESULT;
    fn b18(&self) -> HRESULT;
    fn b19(&self) -> HRESULT;
    fn set(&self, pid: u32, flow: EDataFlow, role: ERole, output: *mut c_void) -> HRESULT;
    fn get(&self, pid: u32, flow: EDataFlow, role: ERole, output: *mut *mut c_void) -> HRESULT;
}

/// The same functions in the same order in Windows 10.
const BEFORE: GUID = GUID::from_u128(0x2a59116d_6c4f_45e0_a74f_707e3fef9258);
fn policy() -> Result<IAudioPolicyConfig> {
    unsafe {
        let all: IUnknown = RoGetActivationFactory(h!("Windows.Media.Internal.AudioPolicyConfig"))?;
        all.cast().or_else(|_| {
            let mut found = std::ptr::null_mut();
            all.query(&BEFORE, &mut found).ok()?;
            Ok(IAudioPolicyConfig::from_raw(found))
        })
    }
}

/// Ask which output was chosen for a program, or choose one first with `to`; empty for none in particular. The answer comes with the
/// program it is about, and is `None` if it could not be done.
pub fn ask(exe: String, to: Option<String>, post: Post<(String, Option<String>)>) {
    crate::util::thread("route", move || {
        let run = || {
            let mut c = Command::new(std::env::current_exe().ok()?);
            c.arg(HELPER).arg(&exe).args(&to).stdin(Stdio::null()).stderr(Stdio::null());
            let out = c.output().ok()?;
            out.status.success().then(|| heard(&String::from_utf8_lossy(&out.stdout)))?
        };
        let answer = run();
        post((exe, answer));
    });
}

/// What the helper does.
pub fn help(exe: &str, to: Option<&str>) -> Result<()> {
    unsafe {
        // Whatever happens here is no news for anybody but the shell, which waits for it.
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(5));
            std::process::exit(1)
        });
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let pids = crate::audio::processes(exe)?;
        let windows = policy()?;
        if let Some(to) = to {
            let output = HSTRING::from(path(to));
            // It is only lent. An empty one is a null pointer, which takes the choice back.
            let raw: *mut c_void = std::mem::transmute_copy(&output);
            for pid in &pids {
                for role in [eConsole, eMultimedia] {
                    windows.set(*pid, eRender, role, raw).ok()?;
                }
            }
        }
        let pid = *pids.first().ok_or(E_FAIL)?;
        let mut raw = std::ptr::null_mut();
        windows.get(pid, eRender, eMultimedia, &mut raw).ok()?;
        let output: HSTRING = std::mem::transmute(raw);
        println!("{}", say(id(&output.to_string_lossy())));
        Ok(())
    }
}
