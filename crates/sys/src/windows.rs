//! Windows.

use std::fs::File;
use std::io::{Error, Read, Write};
use std::os::windows::{io::{AsRawHandle, FromRawHandle, OwnedHandle}, process::CommandExt};
use std::path::Path;
use std::process::{Child, Command};
use std::time::Duration;
use windows_sys::Win32::Foundation::{ERROR_NO_DATA, ERROR_PIPE_CONNECTED, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
use windows_sys::Win32::System::Console::{ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, SetConsoleMode};
use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX, SetErrorMode};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Pipes::{ConnectNamedPipe, CreateNamedPipeW, PIPE_NOWAIT, PIPE_REJECT_REMOTE_CLIENTS, PIPE_WAIT, SetNamedPipeHandleState};
use windows_sys::Win32::System::Threading::{CREATE_SUSPENDED, OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

/// Without this, a program that crashes shows a window and waits for somebody to close it. What it starts inherits the setting.
fn no_windows_for_crashes() {
    // SAFETY: only changes a setting of this process.
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX) };
}

/// Rust starts scripts through `cmd` and refuses arguments that `cmd` would change.
pub const ENDINGS: &[&str] = &[".exe", ".cmd", ".bat"];

pub fn can_run(p: &Path) -> bool {
    p.is_file()
}

/// Older consoles print the codes for colours as text until this is switched on.
pub fn colors() -> bool {
    let h = std::io::stdout().as_raw_handle() as HANDLE;
    let mut mode = 0;
    // SAFETY: `mode` is a valid place, and any handle may be asked.
    unsafe { GetConsoleMode(h, &mut mode) != 0 && SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0 }
}

/// A junction, because making real links needs an administrator.
pub fn link_folder(to: &Path, link: &Path) -> std::io::Result<()> {
    // The shell puts these in only once, and no name has a double quote, so nothing in a name can end the quotes.
    let names = [("HOLDSUP_LINK", link), ("HOLDSUP_TO", to)];
    let o = Command::new("cmd").raw_arg(r#"/d /v:off /c mklink /J "%HOLDSUP_LINK%" "%HOLDSUP_TO%""#).envs(names).output()?;
    if o.status.success() { Ok(()) } else { Err(Error::other(String::from_utf8_lossy(&o.stderr).trim().to_owned())) }
}

/// A job object. Windows ends all processes in it when the last handle is closed, so also when holdsup itself is ended.
pub struct Group(OwnedHandle);

fn own(h: HANDLE) -> std::io::Result<OwnedHandle> {
    // SAFETY: the callers pass a handle that was just made for them.
    if h.is_null() || h == INVALID_HANDLE_VALUE { Err(Error::last_os_error()) } else { Ok(unsafe { OwnedHandle::from_raw_handle(h) }) }
}

fn done(ok: i32) -> std::io::Result<()> {
    if ok == 0 { Err(Error::last_os_error()) } else { Ok(()) }
}

pub fn start(c: &mut Command, memory_mb: u64) -> std::io::Result<(Child, Group)> {
    no_windows_for_crashes();
    // SAFETY: no name and no attributes are needed.
    let job = own(unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) })?;
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    if memory_mb > 0 {
        limits.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_PROCESS_MEMORY;
        limits.ProcessMemoryLimit = (memory_mb as usize) << 20;
    }
    // SAFETY: the struct belongs to the class, and its size is right.
    done(unsafe { SetInformationJobObject(job.as_raw_handle(), JobObjectExtendedLimitInformation, (&raw const limits).cast(), size_of_val(&limits) as u32) })?;
    // It has to be in the job before it can start anything itself.
    let mut child = c.creation_flags(CREATE_SUSPENDED).spawn()?;
    // SAFETY: both handles are open.
    let ready = done(unsafe { AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) }).and_then(|()| resume(child.id()));
    if let Err(e) = ready {
        let _ = child.kill();
        return Err(e);
    }
    Ok((child, Group(job)))
}

/// Lets a new process run. Rust doesn't keep the handle of its first thread, so this looks for it.
fn resume(process: u32) -> std::io::Result<()> {
    // SAFETY: every struct is valid for its call and says its own size, and handles are closed once.
    unsafe {
        let all = own(CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0))?;
        let mut t = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
        let mut more = Thread32First(all.as_raw_handle(), &mut t);
        while more != 0 {
            if t.th32OwnerProcessID == process {
                let thread = own(OpenThread(THREAD_SUSPEND_RESUME, 0, t.th32ThreadID))?;
                return if ResumeThread(thread.as_raw_handle()) == u32::MAX { Err(Error::last_os_error()) } else { Ok(()) };
            }
            more = Thread32Next(all.as_raw_handle(), &mut t);
        }
    }
    Err(Error::other("the new process has no thread"))
}

impl Group {
    pub fn is_over(&self, child: &mut Child) -> bool {
        !matches!(child.try_wait(), Ok(None))
    }
    pub fn kill(&mut self, _: &mut Child) {
        // SAFETY: the handle is open.
        unsafe { TerminateJobObject(self.0.as_raw_handle(), 1) };
    }
}

/// Two named pipes, which a program opens like files.
pub struct Link {
    requests: OwnedHandle,
    replies: OwnedHandle,
}

impl Link {
    pub fn new(c: &mut Command) -> std::io::Result<Self> {
        use std::hash::{BuildHasher, Hasher};
        // Nobody can guess the name and open it first, and `FIRST_PIPE_INSTANCE` fails if somebody made one with that name.
        let random = std::hash::RandomState::new().build_hasher().finish();
        let mut make = |var: &str| {
            let name = format!(r"\\.\pipe\holdsup-{}-{random:016x}-{var}", std::process::id());
            c.env(var, &name);
            let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
            // Both ways, because `open` may not change the mode of a pipe that is only for reading.
            // SAFETY: the name ends with a zero. One client, on this computer only.
            own(unsafe { CreateNamedPipeW(name.as_ptr(), PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_NOWAIT | PIPE_REJECT_REMOTE_CLIENTS, 1, 1 << 16, 1 << 16, 0, std::ptr::null()) })
        };
        Ok(Link { requests: make(super::REQUESTS)?, replies: make(super::REPLIES)? })
    }

    pub fn open(self, go_on: &mut dyn FnMut() -> bool) -> Option<(Box<dyn Write + Send>, Box<dyn Read + Send>)> {
        for pipe in [&self.requests, &self.replies] {
            // Waiting for real would never end if the program dies first.
            // SAFETY: the handle is open, and `mode` is a valid place.
            while unsafe { ConnectNamedPipe(pipe.as_raw_handle(), std::ptr::null_mut()) } == 0 {
                // With `NO_DATA`, the program has already closed it again. What it wrote is still there.
                if [ERROR_PIPE_CONNECTED, ERROR_NO_DATA].contains(&(Error::last_os_error().raw_os_error().unwrap_or(0) as u32)) {
                    break;
                }
                if !go_on() {
                    return None;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
            let mode = PIPE_WAIT;
            done(unsafe { SetNamedPipeHandleState(pipe.as_raw_handle(), &mode, std::ptr::null(), std::ptr::null()) }).ok()?;
        }
        Some((Box::new(File::from(self.requests)), Box::new(File::from(self.replies))))
    }
}

#[cfg(test)]
mod tests {
    use crate::output;
    use std::process::Command;
    use std::time::{Duration, Instant};

    /// Reading would never end if another program had got the end for writing. Those here start at the same time, and some of them stay.
    #[test]
    fn no_input_is_at_its_end() {
        let one = || {
            let mut stays = crate::start(Command::new("ping").args(["-n", "30", "127.0.0.1"]).stdin(crate::no_input()).stdout(std::process::Stdio::null()), 0).unwrap();
            let reads = output(Command::new("findstr").arg("x"), 0, Some(Duration::from_secs(10))).unwrap();
            assert!(stays.ended().is_none());
            reads.expect("it still waits for input");
        };
        std::thread::scope(|s| (0..8).for_each(|_| { s.spawn(one); }));
    }

    #[test]
    fn a_program_that_is_late_ends_with_everything_it_started() {
        let begin = Instant::now();
        let cmd = |code: &str| {
            let mut c = Command::new("cmd");
            c.args(["/c", code]);
            c
        };
        assert!(output(&mut cmd("ping -n 20 127.0.0.1"), 0, Some(Duration::from_millis(500))).unwrap().is_none());
        let o = output(&mut cmd("start /b ping -n 20 127.0.0.1 & echo done"), 0, None).unwrap().unwrap();
        assert!(String::from_utf8_lossy(&o.stdout).contains("done"));
        assert!(begin.elapsed() < Duration::from_secs(10));
    }

    /// Each name would run `echo` in a shell that sees it.
    #[test]
    fn names_of_folders_are_never_run() {
        let d = std::env::temp_dir().join(format!("holdsup-names-{}", std::process::id()));
        for name in ["a&echo INJECTED>pwned&b", "a&echo.>pwned&b", "%OS%^é (1)"] {
            // `>` can't be in a name, but in an argument.
            let to = d.join(name.replace('>', "+"));
            std::fs::create_dir_all(&to).unwrap();
            std::fs::write(to.join("in"), "it").unwrap();
            let script = d.join("compiler.bat");
            std::fs::write(&script, "@echo off\r\nset _arg=%~1\r\necho got %_arg%\r\n").unwrap();
            let run = |arg: &str| output(Command::new(&script).arg(arg).current_dir(&to), 0, None);
            assert!(run(name).is_err(), "{name}");
            assert_eq!(String::from_utf8_lossy(&run("a b").unwrap().unwrap().stdout).trim(), "got a b");
            assert!(!to.join("pwned").exists());
            let link = d.join(format!("link {}", name.replace('>', "+")));
            crate::link_folder(&to, &link).unwrap();
            assert_eq!(std::fs::read_to_string(link.join("in")).unwrap(), "it");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_link_is_apart_from_standard_output() {
        let mut c = Command::new("cmd");
        c.args(["/v:on", "/c", "echo noise& (set /p line=<%HOLDSUP_REQUESTS%& echo got !line!)>%HOLDSUP_REPLIES%"]);
        let link = crate::Link::new(&mut c).unwrap();
        let mut p = crate::start(c.stdout(std::process::Stdio::null()), 0).unwrap();
        let (mut to, mut from) = link.open(&mut p, Duration::from_secs(5)).unwrap();
        to.write_all(b"this\r\n").unwrap();
        let mut said = String::new();
        let _ = from.read_to_string(&mut said);
        assert_eq!(said.trim(), "got this");
    }
}
