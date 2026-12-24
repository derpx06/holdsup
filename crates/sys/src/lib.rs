//! Everything that differs between operating systems: finding and starting other programs, how much memory they get, ending them together
//! with whatever they started, a connection to them apart from standard output, and paths.

use std::ffi::OsStr;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::time::{Duration, Instant};

#[cfg_attr(unix, path = "unix.rs")]
#[cfg_attr(windows, path = "windows.rs")]
mod os;

/// What every program needs to start. Nothing here changes what a compiler makes of the code; variables that do, such as
/// `C_INCLUDE_PATH`, `INCLUDE`, `RUSTFLAGS` and `JAVA_TOOL_OPTIONS`, are left out on purpose.
const KEEP: &[&str] = &["PATH", "LANG", "LC_ALL", "TMPDIR", "TEMP", "TMP"];
/// Windows' own programs and libraries don't work without these, and compilers use them to find each other.
const KEEP_ON_WINDOWS: &[&str] = &[
    "SystemRoot", "SystemDrive", "windir", "COMSPEC", "PATHEXT", "OS", "USERPROFILE", "LOCALAPPDATA", "APPDATA", "ProgramData", "ALLUSERSPROFILE",
    "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "CommonProgramFiles", "CommonProgramFiles(x86)", "CommonProgramW6432",
    "PROCESSOR_ARCHITECTURE", "NUMBER_OF_PROCESSORS",
];

/// A program that sees nothing of the environment but what it needs to start, and the variables in `more`.
pub fn clean(program: impl AsRef<OsStr>, more: &[&str]) -> Command {
    let mut c = command(program);
    let own = if cfg!(windows) { KEEP_ON_WINDOWS } else { &[] };
    c.env_clear().envs(KEEP.iter().chain(own).chain(more).filter_map(|k| Some((*k, std::env::var_os(k)?))));
    c
}

/// Like `Command::new`, but it also finds programs that are scripts on Windows, such as `npm.cmd`.
pub fn command(program: impl AsRef<OsStr>) -> Command {
    let p = program.as_ref();
    let found = p.to_str().filter(|n| !n.contains(['/', '\\'])).and_then(find);
    Command::new(found.as_deref().map_or(p, Path::as_os_str))
}

/// Looks for a program on `PATH`.
pub fn find(name: &str) -> Option<PathBuf> {
    find_in(&std::env::var_os("PATH")?, name)
}

/// Never in a relative folder: that would be in the project, which could bring a program of the same name.
fn find_in(path: &OsStr, name: &str) -> Option<PathBuf> {
    std::env::split_paths(path).filter(|d| d.is_absolute()).find_map(|d| in_folder(&d, name))
}

/// The program `name` in this folder, with the ending that it has on this system.
pub fn in_folder(dir: &Path, name: &str) -> Option<PathBuf> {
    os::ENDINGS.iter().map(|e| dir.join(format!("{name}{e}"))).find(|p| os::can_run(p))
}

/// The user's home, for a program that keeps caches there. A container can have a user without one, or with `/`, where nothing can be written.
#[cfg(unix)]
pub fn home() -> Option<PathBuf> {
    std::env::home_dir().filter(|h| h.is_absolute() && os::can_write(h))
}

/// Python 3 has three names on Windows. Without Python, two of them can still be there and only point to Microsoft's shop.
pub fn python() -> PathBuf {
    if !cfg!(windows) {
        return "python3".into();
    }
    static FOUND: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    let ask = |(name, first): (&str, &[&str])| {
        let code = "import sys; sys.stdout.reconfigure(encoding='utf-8'); print(sys.executable)";
        let o = Command::new(find(name)?).args(first).args(["-I", "-c", code]).stdin(Stdio::null()).output().ok()?;
        let path = PathBuf::from(String::from_utf8(o.stdout).ok()?.trim());
        (o.status.success() && path.is_file()).then_some(path)
    };
    FOUND.get_or_init(|| [("python3", &[][..]), ("python", &[]), ("py", &["-3"])].into_iter().find_map(ask).unwrap_or_else(|| "python3".into())).clone()
}

/// Another program, with everything that it starts. All of it ends when this is dropped.
pub struct Process {
    pub child: Child,
    group: os::Group,
}

/// Windows' shell runs scripts, and many of them give it an argument once more without quotes: Kotlin's `kotlinc.bat` has `set _arg=%~1`, and
/// then what comes after an `&` is a command. Rust's own quotes don't help there. So an argument with such a character is an error.
fn no_shell(c: &Command) -> std::io::Result<()> {
    let (program, args) = (c.get_program().to_string_lossy(), c.get_args().map(|a| a.to_string_lossy()).collect::<Vec<_>>());
    let Some(bad) = for_shell(&program, &args) else { return Ok(()) };
    let said = format!("it is a script, and Windows' shell could run a part of {bad:?}. Use names of folders without & | < > ^ % ! \" ( )");
    Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, said))
}

/// What a script must not get.
fn for_shell<'a>(program: &'a str, args: &'a [impl AsRef<str>]) -> Option<&'a str> {
    // Windows leaves out dots and spaces at the end of a name.
    let name = program.trim_end_matches(['.', ' ']).to_lowercase();
    if ![".bat", ".cmd"].iter().any(|e| name.ends_with(e)) {
        return None;
    }
    // Rust puts the name of the script itself between quotes, where only these two still mean something.
    if program.contains(['%', '"']) {
        return Some(program);
    }
    // A `)` can end a block, and `else` can follow it.
    args.iter().map(AsRef::as_ref).find(|a| a.contains(['&', '|', '<', '>', '^', '%', '!', '"', '(', ')', '\r', '\n']))
}

/// Runs a program to its end, without any limit.
pub fn run(c: &mut Command) -> std::io::Result<Output> {
    no_shell(c)?;
    c.stdin(no_input()).output()
}

/// Starts a program. Each process in it may write to at most `memory_mb` of memory, 0 for no limit.
pub fn start(c: &mut Command, memory_mb: u64) -> std::io::Result<Process> {
    no_shell(c)?;
    os::start(c, memory_mb).map(|(child, group)| Process { child, group })
}

impl Process {
    /// How the program ended, if it did. What it left running ends then, too.
    pub fn ended(&mut self) -> Option<ExitStatus> {
        if !self.group.is_over(&mut self.child) {
            return None;
        }
        self.stop()
    }

    /// Whether something else ended it by force: the watch over its memory on a Mac, or a system that has no memory left.
    pub fn killed(&mut self) -> bool {
        for _ in 0..20 {
            if let Some(_s) = self.ended() {
                #[cfg(unix)]
                return std::os::unix::process::ExitStatusExt::signal(&_s) == Some(9);
                #[cfg(not(unix))]
                return false;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    }

    /// Ends all of it now.
    pub fn stop(&mut self) -> Option<ExitStatus> {
        self.group.kill(&mut self.child);
        self.child.wait().ok()
    }

    /// Collects what the program prints to pipes. `None` if it doesn't end in time.
    pub fn output(mut self, limit: Option<Duration>) -> Option<Output> {
        fn drain(r: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<Vec<u8>> {
            std::thread::spawn(move || {
                let mut b = Vec::new();
                let _ = r.map(|mut r| r.read_to_end(&mut b));
                b
            })
        }
        drop(self.child.stdin.take());
        let (out, err) = (drain(self.child.stdout.take()), drain(self.child.stderr.take()));
        let end = limit.map(|l| Instant::now() + l);
        let status = loop {
            if let Some(s) = self.ended() {
                break s;
            }
            if end.is_some_and(|e| Instant::now() >= e) {
                return None;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        Some(Output { status, stdout: out.join().unwrap_or_default(), stderr: err.join().unwrap_or_default() })
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Runs a program to its end, without any input. `Ok(None)` if it is late.
pub fn output(c: &mut Command, memory_mb: u64, limit: Option<Duration>) -> std::io::Result<Option<Output>> {
    Ok(start(c.stdin(no_input()).stdout(Stdio::piped()).stderr(Stdio::piped()), memory_mb)?.output(limit))
}

/// The variables that tell a program which files to open for the two directions of a `Link`.
pub const REQUESTS: &str = "HOLDSUP_REQUESTS";
pub const REPLIES: &str = "HOLDSUP_REPLIES";

/// A connection to another program that is not its standard output, because whatever the user's code prints goes there. The program opens
/// two files whose names it gets: every language can do that, on every system.
pub struct Link(os::Link);

impl Link {
    pub fn new(c: &mut Command) -> std::io::Result<Self> {
        os::Link::new(c).map(Link)
    }
    /// Waits until the program has opened both, and returns our two ends. `None` if it ends before that, or doesn't in time.
    pub fn open(self, p: &mut Process, limit: Duration) -> Option<(Box<dyn Write + Send>, Box<dyn Read + Send>)> {
        let end = Instant::now() + limit;
        self.0.open(&mut || p.ended().is_none() && Instant::now() < end)
    }
}

/// Whether the text on this terminal can have colours. Switches them on where that is needed.
pub fn colors() -> bool {
    os::colors()
}

/// The real path of a file, as other programs take it.
pub fn real(p: &Path) -> std::io::Result<PathBuf> {
    let r = p.canonicalize()?;
    Ok(if cfg!(windows) { r.to_str().and_then(plain).map(PathBuf::from).unwrap_or(r) } else { r })
}

/// Windows writes real paths as `\\?\C:\a`, which Node, Python and compilers don't all take. The short form, if it means the same.
fn plain(p: &str) -> Option<String> {
    let rest = p.strip_prefix(r"\\?\")?;
    let short = rest.strip_prefix(r"UNC\").map_or_else(|| rest.to_owned(), |r| format!(r"\\{r}"));
    let is_path = short.starts_with(r"\\") || short.as_bytes().get(1) == Some(&b':');
    // Only the long form can have these: long paths, and names that Windows would change.
    let odd = |part: &str| {
        let name = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        let device = ["CON", "PRN", "AUX", "NUL"].contains(&name.as_str()) || name.len() == 4 && (name.starts_with("COM") || name.starts_with("LPT"));
        part.ends_with(['.', ' ']) || device
    };
    (is_path && short.len() < 260 && !short.split('\\').any(odd)).then_some(short)
}

/// For a program that should find nothing on standard input. On Windows, some take `Stdio::null()` for a console: reading fails in Dart, and
/// Erlang then prints nothing any more, either.
pub fn no_input() -> Stdio {
    match std::io::pipe() {
        Ok((end, _)) if cfg!(windows) => end.into(),
        _ => Stdio::null(),
    }
}

/// Puts the file `new` in the place of `old`, which another check could be running or reading.
pub fn replace(new: &Path, old: &Path) -> std::io::Result<()> {
    let until = Instant::now() + Duration::from_secs(if cfg!(windows) { 5 } else { 0 });
    // Windows can't delete a program that runs, only give it another name.
    let mut away = old.as_os_str().to_owned();
    away.push(format!(".{}.old", std::process::id()));
    loop {
        // Another check could have been faster.
        if std::fs::read(new).is_ok_and(|n| std::fs::read(old).is_ok_and(|o| n == o)) {
            let _ = std::fs::remove_file(new);
            return Ok(());
        }
        let Err(e) = std::fs::rename(new, old) else { return Ok(()) };
        if Instant::now() >= until {
            return Err(e);
        }
        // Only wait if that didn't work either, so that others don't find nothing there for long.
        if std::fs::rename(old, &away).is_err() {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// Makes `link` lead to the folder `to`, whatever it was before.
pub fn link_folder(to: &Path, link: &Path) -> std::io::Result<()> {
    let _ = std::fs::remove_file(link).or_else(|_| std::fs::remove_dir(link));
    os::link_folder(to, link)
}

/// Between the folders of a class path.
pub const PATH_SEPARATOR: &str = if cfg!(windows) { ";" } else { ":" };

/// A path as it is in the ids of contracts, which are the same on every system.
pub fn slashed(p: &Path) -> String {
    let s = p.display().to_string();
    if cfg!(windows) { s.replace('\\', "/") } else { s }
}

/// Without the line ends of Windows, which Git can put into every text file.
pub fn unix_lines(text: &[u8]) -> Vec<u8> {
    let kept = |i: &usize| !(text[*i] == b'\r' && text.get(i + 1) == Some(&b'\n'));
    (0..text.len()).filter(kept).map(|i| text[i]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_script_gets_what_a_shell_could_run() {
        for bad in ["C:/a&calc&/b", "a|b", "a<b", "a>b", "a^b", "%x%", "!x!", "a\"b", "a) else calc (b", "a\nb", "a\rb"] {
            for script in ["C:/a/kotlinc.bat", "npm.CMD", "x.Bat. "] {
                assert_eq!(for_shell(script, &["-d", bad]), Some(bad), "{script}");
            }
            assert_eq!(for_shell("C:/a/java.exe", &[bad]), None);
        }
        assert_eq!(for_shell("C:/a/kotlinc.bat", &["-d", "C:/Tom's files/é;$x"]), None);
        assert_eq!(for_shell("C:/Program Files (x86)/a & b/x.cmd", &["-d"]), None);
        assert_eq!(for_shell("C:/%x%/x.cmd", &["-d"]), Some("C:/%x%/x.cmd"));
    }

    #[test]
    fn a_program_that_runs_can_be_replaced() {
        let d = std::env::temp_dir().join(format!("holdsup-replace-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let [new, old] = ["new.exe", "old.exe"].map(|n| d.join(n));
        let me = std::env::current_exe().unwrap();
        std::fs::copy(&me, &old).unwrap();
        // The copy waits in the test below.
        let mut p = loop {
            match Command::new(&old).args(["--exact", "tests::waits", "--ignored"]).stdout(Stdio::null()).stdin(Stdio::piped()).spawn() {
                // Another test started a program while the copy was still open, and that one has it, too, for a moment.
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => std::thread::sleep(Duration::from_millis(10)),
                p => break p.unwrap(),
            }
        };
        for text in ["other", "other", "third"] {
            std::fs::write(&new, text).unwrap();
            replace(&new, &old).unwrap();
            assert!(std::fs::read_to_string(&old).unwrap() == text && !new.exists());
        }
        assert!(p.try_wait().unwrap().is_none());
        drop(p.stdin.take());
        p.wait().unwrap();
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    #[ignore = "another test starts it"]
    fn waits() {
        let _ = std::io::stdin().read(&mut [0]);
    }

    #[test]
    fn real_paths_of_windows() {
        assert_eq!(plain(r"\\?\C:\Users\Jörg K\a.ts").as_deref(), Some(r"C:\Users\Jörg K\a.ts"));
        assert_eq!(plain(r"\\?\UNC\server\share\a").as_deref(), Some(r"\\server\share\a"));
        for same in [r"C:\a", r"\\?\Volume{1}\a", r"\\?\C:\a.\b", r"\\?\C:\nul.txt", &format!(r"\\?\C:\{}", "a".repeat(300))] {
            assert_eq!(plain(same), None, "{same}");
        }
    }

    #[test]
    fn line_ends() {
        assert_eq!(unix_lines(b"a\r\nb\rc\n\r\n\r"), b"a\nb\rc\n\n\r");
    }

    #[test]
    fn never_looks_for_programs_in_the_project() {
        assert_eq!(find_in(OsStr::new(if cfg!(windows) { ".;bin;" } else { ".:bin:" }), "cargo"), None);
        assert!(find(if cfg!(windows) { "cmd" } else { "sh" }).is_some_and(|p| p.is_absolute()));
    }
}
