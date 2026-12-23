//! Linux and macOS.

use std::io::{Error, PipeReader, PipeWriter, Read, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::{ffi::OsStrExt, fs::PermissionsExt, process::CommandExt};
use std::path::Path;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicI32, Ordering::SeqCst};

pub const ENDINGS: &[&str] = &[""];

pub fn can_run(p: &Path) -> bool {
    p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

pub fn can_write(dir: &Path) -> bool {
    let name = std::ffi::CString::new(dir.as_os_str().as_bytes());
    // SAFETY: `name` ends with a zero byte and lives longer than the call.
    dir.is_dir() && name.is_ok_and(|n| unsafe { libc::access(n.as_ptr(), libc::W_OK) } == 0)
}

pub fn colors() -> bool {
    true
}

pub fn link_folder(to: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(to, link)
}

/// A process group: the program is its leader, and what it starts belongs to it.
pub struct Group {
    leader: i32,
    slot: Option<&'static AtomicI32>,
    #[cfg(not(target_os = "linux"))]
    watch: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

/// All groups that are running. Ctrl-C only reaches holdsup's own group, so it has to pass that on.
// ponytail: if more run at once, Ctrl-C leaves the rest to end by themselves when their input closes.
static RUNNING: [AtomicI32; 256] = [const { AtomicI32::new(0) }; 256];

extern "C" fn end_all(signal: i32) {
    for leader in RUNNING.iter().map(|r| r.load(SeqCst)).filter(|l| *l > 0) {
        // SAFETY: `kill`, `signal` and `raise` may be called in a signal handler.
        unsafe { libc::kill(-leader, libc::SIGKILL) };
    }
    unsafe {
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
    }
}

fn pass_signals_on() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        for s in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            // SAFETY: the handler only does what is allowed in one. A signal that is ignored, as under `nohup`, stays ignored.
            unsafe {
                if libc::signal(s, end_all as *const () as libc::sighandler_t) == libc::SIG_IGN {
                    libc::signal(s, libc::SIG_IGN);
                }
            }
        }
    });
}

pub fn start(c: &mut Command, memory_mb: u64) -> std::io::Result<(Child, Group)> {
    pass_signals_on();
    c.process_group(0);
    #[cfg(target_os = "linux")]
    if memory_mb > 0 {
        // Only what it can write to. Many programs reserve far more than they use.
        let limit = libc::rlimit { rlim_cur: memory_mb << 20, rlim_max: memory_mb << 20 };
        // SAFETY: between fork and exec, this only makes one system call and allocates nothing.
        unsafe { c.pre_exec(move || if libc::setrlimit(libc::RLIMIT_DATA, &limit) == 0 { Ok(()) } else { Err(Error::last_os_error()) }) };
    }
    let child = c.spawn()?;
    let leader = child.id() as i32;
    let slot = RUNNING.iter().find(|r| r.compare_exchange(0, leader, SeqCst, SeqCst).is_ok());
    #[cfg(not(target_os = "linux"))]
    let watch = watch(leader, memory_mb);
    Ok((child, Group { leader, slot, #[cfg(not(target_os = "linux"))] watch }))
}

impl Group {
    /// Whether the program has ended. It stays a zombie, so that nobody else gets its number before `kill`.
    pub fn is_over(&self, _: &mut Child) -> bool {
        // SAFETY: `info` is a valid place for the length of the call, and all zeros is a value of it.
        unsafe {
            let mut info: libc::siginfo_t = std::mem::zeroed();
            let failed = libc::waitid(libc::P_PID, self.leader as libc::id_t, &mut info, libc::WEXITED | libc::WNOHANG | libc::WNOWAIT) != 0;
            // Someone has already waited for it.
            failed || info.si_signo != 0
        }
    }

    pub fn kill(&mut self, _: &mut Child) {
        if self.leader > 0 {
            #[cfg(not(target_os = "linux"))]
            self.watch.store(true, SeqCst);
            if let Some(s) = self.slot {
                s.store(0, SeqCst);
            }
            // SAFETY: the leader was not waited for yet, so the number still means this group.
            unsafe { libc::kill(-self.leader, libc::SIGKILL) };
            self.leader = 0;
        }
    }
}

/// macOS takes limits for memory, but doesn't keep to them. So this looks how much each process uses, and ends the group if one uses too much.
// ponytail: looks 20 times a second. A program can go over the limit for that long.
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn watch(leader: i32, memory_mb: u64) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
    let over = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop = over.clone();
    if memory_mb > 0 {
        std::thread::spawn(move || {
            while !stop.load(SeqCst) {
                if members(leader).into_iter().any(|p| used(p) > memory_mb << 20) {
                    // SAFETY: `stop` is set before the number of the group can mean another one.
                    unsafe { libc::kill(-leader, libc::SIGKILL) };
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        });
    }
    over
}

#[cfg(target_os = "macos")]
fn members(leader: i32) -> Vec<i32> {
    let mut all = [0i32; 1024];
    // SAFETY: the size is that of the list. It returns how many it wrote.
    let n = unsafe { libc::proc_listpgrppids(leader, all.as_mut_ptr().cast(), std::mem::size_of_val(&all) as i32) };
    all[..n.clamp(0, 1024) as usize].to_vec()
}
#[cfg(target_os = "macos")]
fn used(process: i32) -> u64 {
    // SAFETY: the struct belongs to the flavor, and all zeros is a value of it.
    unsafe {
        let mut info: libc::rusage_info_v2 = std::mem::zeroed();
        if libc::proc_pid_rusage(process, libc::RUSAGE_INFO_V2, (&raw mut info).cast()) == 0 { info.ri_phys_footprint } else { 0 }
    }
}

/// The same through `/proc`. Linux doesn't need it, but this way `watch` can be tested there.
#[cfg(not(target_os = "macos"))]
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn members(leader: i32) -> Vec<i32> {
    let all = std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.parse().ok());
    // SAFETY: only asks a question.
    all.filter(|p| unsafe { libc::getpgid(*p) } == leader).collect()
}
#[cfg(not(target_os = "macos"))]
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn used(process: i32) -> u64 {
    let status = std::fs::read_to_string(format!("/proc/{process}/status")).unwrap_or_default();
    let kb = status.lines().find_map(|l| l.strip_prefix("RssAnon:")?.trim().strip_suffix(" kB")?.parse::<u64>().ok());
    kb.unwrap_or(0) << 10
}

/// Two pipes. The program gets its ends under the names `/dev/fd/N`.
pub struct Link {
    requests: PipeWriter,
    replies: PipeReader,
}

impl Link {
    pub fn new(c: &mut Command) -> std::io::Result<Self> {
        let (theirs_in, requests) = std::io::pipe()?;
        let (replies, theirs_out) = std::io::pipe()?;
        c.env(super::REQUESTS, format!("/dev/fd/{}", theirs_in.as_raw_fd())).env(super::REPLIES, format!("/dev/fd/{}", theirs_out.as_raw_fd()));
        // They would be closed when the program starts. Only the new process changes that, so no other program gets them.
        let keep = move || [theirs_in.as_raw_fd(), theirs_out.as_raw_fd()].into_iter().try_for_each(stay_open);
        // SAFETY: between fork and exec, this only makes system calls and allocates nothing.
        unsafe { c.pre_exec(keep) };
        Ok(Link { requests, replies })
    }
    pub fn open(self, _: &mut dyn FnMut() -> bool) -> Option<(Box<dyn Write + Send>, Box<dyn Read + Send>)> {
        Some((Box::new(self.requests), Box::new(self.replies)))
    }
}

fn stay_open(fd: RawFd) -> std::io::Result<()> {
    // SAFETY: changes a flag of a descriptor that is open.
    if unsafe { libc::fcntl(fd, libc::F_SETFD, 0) } == 0 { Ok(()) } else { Err(Error::last_os_error()) }
}

#[cfg(test)]
mod tests {
    use crate::{output, start};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    fn sh(code: &str) -> Command {
        let mut c = Command::new("sh");
        c.args(["-c", code]);
        c
    }

    #[test]
    fn a_program_that_is_late_ends_with_everything_it_started() {
        let begin = Instant::now();
        // Without the group, reading would wait for the `sleep`, which has the same standard output.
        assert!(output(&mut sh("sleep 20 & sleep 20"), 0, Some(Duration::from_millis(200))).unwrap().is_none());
        let o = output(&mut sh("sleep 20 & echo done"), 0, None).unwrap().unwrap();
        assert_eq!((o.status.success(), &o.stdout[..]), (true, &b"done\n"[..]));
        assert!(begin.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn the_watcher_ends_a_program_that_takes_too_much() {
        let python = "import time; b = bytearray(200 << 20); time.sleep(20)";
        // In a process that the program started, not in the program itself.
        let mut p = start(sh("python3 -c \"$0\" & wait").arg(python).stdin(Stdio::null()), 0).unwrap();
        let over = super::watch(p.child.id() as i32, 100);
        let begin = Instant::now();
        while p.ended().is_none() {
            assert!(begin.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(20));
        }
        over.store(true, super::SeqCst);
    }

    #[test]
    fn a_link_is_apart_from_standard_output() {
        let mut c = sh("echo noise; read line < \"$HOLDSUP_REQUESTS\"; echo \"got $line\" > \"$HOLDSUP_REPLIES\"");
        let link = crate::Link::new(&mut c).unwrap();
        let mut p = start(c.stdout(Stdio::null()), 0).unwrap();
        drop(c);
        let (mut to, mut from) = link.open(&mut p, Duration::from_secs(5)).unwrap();
        to.write_all(b"this\n").unwrap();
        let mut said = String::new();
        from.read_to_string(&mut said).unwrap();
        assert_eq!(said, "got this\n");
    }
}
