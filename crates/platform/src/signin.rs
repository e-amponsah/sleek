//! Being there right after signing in. Windows holds the programs in its `Run` list back until the computer has calmed down, which takes a
//! minute and more on a busy one, and then starts them one after the other. A task of the Task Scheduler starts at once. It
//! needs no administrator, as long as it is for the user who makes it.
use std::path::Path;
use std::time::{Duration, Instant};
use windows::core::{w, Result, BSTR};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
use windows::Win32::System::TaskScheduler::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetShellWindow};

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
/// Without a priority of its own a task runs below everything else, and on battery it would not run at all.
fn definition(user: &str, program: &str, args: &str) -> String {
    let (user, program, args) = (escape(user), escape(program), escape(args));
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>Starts Sleek right after signing in. Sleek makes and removes this itself: Settings, Start with Windows.</Description></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId></LogonTrigger></Triggers>
  <Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>false</AllowHardTerminate>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author"><Exec><Command>{program}</Command><Arguments>{args}</Arguments></Exec></Actions>
</Task>"#
    )
}

/// All tasks lie in one place, also those of other users.
fn name(user: &str) -> BSTR {
    format!("Sleek for {}", user.replace(['\\', '/'], " ")).into()
}
fn user() -> String {
    let var = |v| std::env::var(v).unwrap_or_default();
    format!("{}\\{}", var("USERDOMAIN"), var("USERNAME"))
}
fn folder() -> Result<ITaskFolder> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let s: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let none = VARIANT::default();
        s.Connect(&none, &none, &none, &none)?;
        s.GetFolder(&BSTR::from("\\"))
    }
}

/// Start this program when the user signs in. One that is there already stays as it is, also when somebody has switched it off.
pub fn set(program: &Path, args: &str) -> Result<()> {
    let (folder, user, program) = (folder()?, user(), program.to_string_lossy());
    let none = VARIANT::default();
    unsafe {
        let there = folder.GetTask(&name(&user)).and_then(|t| t.Xml()).is_ok_and(|x| x.to_string().contains(&format!("<Command>{}</Command>", escape(&program))));
        if !there {
            folder.RegisterTask(&name(&user), &definition(&user, &program, args).into(), TASK_CREATE_OR_UPDATE.0, &none, &none, TASK_LOGON_INTERACTIVE_TOKEN, &none)?;
        }
    }
    Ok(())
}
pub fn remove() {
    if let Ok(f) = folder() {
        let _ = unsafe { f.DeleteTask(&name(&user()), 0) };
    }
}

/// A task can be faster than Explorer. Wait until there is a desktop and a taskbar, but not for ever.
pub fn wait_for_desktop(time: Duration) {
    let since = Instant::now();
    let ready = || unsafe { !GetShellWindow().is_invalid() && FindWindowW(w!("Shell_TrayWnd"), None).is_ok() };
    while !ready() && since.elapsed() < time {
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_task_can_be_read_by_windows() {
        let xml = definition(r"PC\Tom & <Ann>", r"C:\Tom & Ann\sleek.exe", "\"\" --signin");
        assert!(xml.contains(r"<Command>C:\Tom &amp; Ann\sleek.exe</Command><Arguments>&quot;&quot; --signin</Arguments>"));
        // Only looked at, nothing is written.
        let (folder, none) = (folder().unwrap(), VARIANT::default());
        let xml = definition(&user(), r"C:\Tom & Ann\sleek.exe", "\"\" --signin");
        unsafe { folder.RegisterTask(&name("nobody"), &xml.into(), TASK_VALIDATE_ONLY.0, &none, &none, TASK_LOGON_INTERACTIVE_TOKEN, &none) }
            .map(drop)
            .or_else(|e| if e.code().is_ok() { Ok(()) } else { Err(e) })
            .unwrap();
    }
}
