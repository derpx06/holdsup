//! Starts the programs that run real code in languages that need more than one command for it. Most have to be compiled first.
//!
//! What a compiler makes goes to `.holdsup/LANGUAGE`, and is made again for every check. Whether it is still up to date can't be told: code can
//! come from any folder, through links, or from a compiler that was updated. If the compiler fails, what it said is the answer.

use engine::runner::MEMORY_MB;
use std::collections::{BTreeMap, BTreeSet};
use std::env::consts::EXE_SUFFIX;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use sys::slashed;

/// A program that is ready to answer requests.
pub struct Start {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

/// The first build on a new machine can be slow.
const COMPILE: Duration = Duration::from_secs(600);

/// Makes the runner for the proof files `files` of the language in the folder `here`, for the project `root`.
pub fn runner(here: &Path, root: &Path, files: &[PathBuf]) -> Result<Start, String> {
    let language = here.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let files: Vec<String> = files.iter().map(|f| slashed(f)).collect();
    let j = Job { out: root.join(".holdsup").join(&language), here, root, files: &files };
    let own = |name: &str| slashed(&here.join(name));
    let root = slashed(root);
    let before = before(&root);
    let app = slashed(&j.app());
    let start = |program: &str, first: &[&str], files: &[String]| Start {
        program: program.into(),
        args: first.iter().map(|a| (*a).to_owned()).chain(files.iter().cloned()).collect(),
        env: vec![],
    };
    let with = |s: Start, name: &str, value: &str| Start { env: vec![(name.into(), value.into())], ..s };
    Ok(match language.as_str() {
        "lua" => start("lua", &[&own("runner.lua"), before], &files),
        "php" => start("php", &[&own("runner.php")], &files),
        "r" => start("Rscript", &["--vanilla", &own("runner.R"), &root], &files),
        "julia" => {
            let s = start("julia", &["--startup-file=no", "-O1", &own("runner.jl"), &root], &files);
            if j.root.join("Project.toml").exists() { with(s, "JULIA_PROJECT", &root) } else { s }
        }
        "csharp" => {
            j.build(csharp)?;
            start("dotnet", &[&j.made("bin/Runner.dll"), before], &[])
        }
        "dart" => {
            j.build(dart)?;
            start("dart", &[&j.made("app.dill"), before], &[])
        }
        "elixir" => {
            j.build(elixir)?;
            // An application in an umbrella project has it in the folder of the whole project.
            // No brackets, because on Windows `mix` is a script.
            let build = "IO.puts [10, Mix.Project.build_path]";
            let ask = |j: &Job| j.ask("mix", &["run", "--no-compile", "--no-deps-check", "--no-start", "-e", build], j.root);
            let made = if j.root.join("mix.exs").exists() { ask(&j)?.lines().last().unwrap_or("").to_owned() } else { format!("{root}/_build/dev") };
            let ours = [&["-pa", &format!("{made}/lib/*/ebin"), &own("runner.exs"), &root].map(str::to_owned)[..], &files].concat();
            // On Windows, `elixir` is a script that can't take every path. This is the program that it starts, and how.
            let lib = sys::find("elixir").filter(|p| p.extension().is_some_and(|e| e == "bat")).and_then(|p| Some(p.parent()?.parent()?.join("lib")));
            match lib.filter(|l| l.join("elixir/ebin").is_dir()).map(|l| slashed(&l)) {
                Some(lib) => start("erl", &["-noshell", "-elixir_root", &lib, "-pa", &format!("{lib}/elixir/ebin"), "-s", "elixir", "start_cli", "-extra"], &ours),
                None => start("elixir", &[], &ours),
            }
        }
        "haskell" => {
            j.build(haskell)?;
            start(&app, &[before], &[])
        }
        "kotlin" => {
            j.build(kotlin)?;
            start("java", &["-XX:TieredStopAtLevel=1", "-cp", &read(&j.out.join("classpath"))?, "holdsup.RunnerKt", &root], &files)
        }
        "scala" => {
            j.build(scala)?;
            start("java", &["-XX:TieredStopAtLevel=1", "-cp", &read(&j.out.join("classpath"))?, "holdsup.runner", &root], &files)
        }
        "ocaml" => {
            j.build(ocaml)?;
            // Without a limit (in words), endless recursion could take a gigabyte.
            with(start(&app, &[before], &[]), "OCAMLRUNPARAM", "l=32M")
        }
        "swift" => {
            j.build(swift)?;
            // Without this, every crash takes seconds to print a report that nobody sees.
            with(start(&app, &[before], &[]), "SWIFT_BACKTRACE", "enable=no")
        }
        "zig" => {
            j.build(zig)?;
            start(&app, &[], &[])
        }
        other => return Err(format!("nobody wrote down how to start `{other}`, which is a bug in holdsup")),
    }
    .at_home(Some(j.root)))
}

/// holdsup's program for Go, which reads code and also runs it. It is in the user's cache. Go only does the work again when something changed.
pub fn go(here: &Path, what: &str) -> Result<Start, String> {
    static BUILT: std::sync::OnceLock<Result<PathBuf, String>> = std::sync::OnceLock::new();
    let build = || {
        let dir = crate::work::cache_dir().ok_or("there is no folder for caches. Set HOME")?;
        std::fs::create_dir_all(&dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
        // Another check can be running the program, or another version of holdsup can have its own.
        let version = crate::work::hash(here.display().to_string().as_bytes());
        let program = dir.join(format!("holdsup-go-{}{EXE_SUFFIX}", &version[..12]));
        let made = dir.join(format!("holdsup-go-{}-{}{EXE_SUFFIX}", &version[..12], std::process::id()));
        // Go leaves a program alone that is up to date.
        let _ = std::fs::copy(&program, &made);
        let done = (|| {
            let mut c = sys::command("go");
            // The settings are for the project.
            c.envs(home(None)).envs([("GOFLAGS", ""), ("GOENV", "off"), ("GOWORK", "off")]).env_remove("GOOS").env_remove("GOARCH").env_remove("GOEXPERIMENT");
            c.arg("build").arg("-C").arg(here).arg("-o").arg(&made).arg("./cmd/holdsup-go");
            let o = sys::output(&mut c, 0, Some(COMPILE)).map_err(|e| format!("can't start `go`: {e}"))?.ok_or("`go build` did not finish")?;
            if !o.status.success() {
                return Err(format!("Go can't build holdsup's own program: {}", String::from_utf8_lossy(&o.stderr).trim()));
            }
            sys::replace(&made, &program).map_err(|e| format!("can't write {}: {e}", program.display()))?;
            Ok(program)
        })();
        let _ = std::fs::remove_file(&made);
        // What `replace` had to put aside. On Windows, those that still run stay.
        for f in std::fs::read_dir(&dir).into_iter().flatten().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "old")) {
            let _ = std::fs::remove_file(f.path());
        }
        done
    };
    let program = BUILT.get_or_init(build).clone()?;
    Ok(Start { program, args: vec![here.display().to_string(), what.to_owned()], env: vec![] }.at_home(None))
}

/// What the names of all files in this folder start with, up to the `/`. Only `/` and `C:/` already end with one.
fn before(root: &str) -> &str {
    root.strip_suffix('/').unwrap_or(root)
}

/// Where packages are. None of these changes what the code of a package means.
const PACKAGES: &[&str] = &["JULIA_DEPOT_PATH", "R_LIBS", "R_LIBS_USER", "R_LIBS_SITE", "NUGET_PACKAGES", "MIX_HOME", "HEX_HOME"];

/// Compilers need a home for their caches. Without one that can be used, it is a folder in the project. Never for Go, whose reader decides what
/// is `PROVEN`: a pull request could bring that folder along, with a changed reader in the cache.
fn home(project: Option<&Path>) -> Vec<(String, String)> {
    let set = PACKAGES.iter().filter(|_| project.is_some()).filter_map(|k| Some(((*k).to_owned(), std::env::var(k).ok()?)));
    #[cfg(unix)]
    let set = set.chain(sys::home().or_else(|| {
        let own = project?.join(".holdsup/home");
        std::fs::create_dir_all(&own).ok()?;
        Some(own)
    }).map(|h| ("HOME".to_owned(), h.display().to_string())));
    set.collect()
}

impl Start {
    fn at_home(mut self, project: Option<&Path>) -> Self {
        self.env.extend(home(project));
        self
    }
}

struct Job<'a> {
    /// holdsup's own files for the language.
    here: &'a Path,
    /// The project.
    root: &'a Path,
    /// For everything that is made.
    out: PathBuf,
    /// The proof files, with `/` on every system, as all paths that a language gets to see.
    files: &'a [String],
}

impl Job<'_> {
    fn made(&self, name: &str) -> String {
        slashed(&self.out.join(name))
    }
    /// The same for a compiler that runs in the project. On Windows, some are scripts that can't take every path.
    fn near(&self, name: &str) -> String {
        slashed(&self.out.strip_prefix(self.root).unwrap_or(&self.out).join(name))
    }
    fn app(&self) -> PathBuf {
        self.out.join(format!("app{EXE_SUFFIX}"))
    }

    /// Compiles. Until this check ends, no other one can do the same in the same folder: it would swap the program under our feet.
    fn build(&self, compile: fn(&Job) -> Result<(), String>) -> Result<(), String> {
        static OURS: Mutex<BTreeMap<PathBuf, File>> = Mutex::new(BTreeMap::new());
        std::fs::create_dir_all(&self.out).map_err(|e| format!("can't create {}: {e}", self.out.display()))?;
        let mut ours = OURS.lock().unwrap_or_else(PoisonError::into_inner);
        if !ours.contains_key(&self.out) {
            let name = self.out.join("lock");
            let file = File::options().write(true).create(true).truncate(false).open(&name).map_err(|e| format!("can't write {}: {e}", name.display()))?;
            if matches!(file.try_lock(), Err(TryLockError::WouldBlock)) {
                eprintln!("waiting for another check of the same project");
                file.lock().map_err(|e| format!("can't lock {}: {e}", name.display()))?;
            }
            ours.insert(self.out.clone(), file);
        }
        // If the compiler fails to make a new one without saying so, there must be no old one.
        for old in [self.app(), self.out.join("app.jar"), self.out.join("app.dill"), self.out.join("bin/Runner.dll")] {
            // Windows can't delete a program that runs, and one that was just ended is not gone at once.
            let until = Instant::now() + Duration::from_secs(if cfg!(windows) { 5 } else { 0 });
            while let Err(e) = std::fs::remove_file(&old) {
                if e.kind() == std::io::ErrorKind::NotFound {
                    break;
                }
                if Instant::now() >= until {
                    return Err(format!("can't delete {}: {e}", old.display()));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        compile(self)
    }

    /// The source files of the project, without the proof files, and then the proof files that were asked for.
    fn sources(&self, skip: &[&str], endings: &[&str], but: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        walk(self.root, skip, &mut |f| {
            let name = f.file_name().unwrap_or_default().to_string_lossy();
            if endings.iter().any(|e| name.ends_with(e)) && !but.iter().any(|b| if b.starts_with(['.', '_']) { name.ends_with(b) } else { name == *b }) {
                out.push(slashed(f));
            }
        });
        out.extend(self.files.iter().cloned());
        out
    }

    /// holdsup's own files with this ending.
    fn own(&self, ending: &str) -> Vec<String> {
        let all = std::fs::read_dir(self.here).into_iter().flatten().flatten().map(|e| slashed(&e.path()));
        all.filter(|f| f.ends_with(ending)).collect()
    }

    /// Runs a compiler in `cwd`. An `Err` has what it said.
    fn run(&self, program: &str, args: &[&str], cwd: &Path, env: &[(&str, &str)]) -> Result<(), String> {
        let log = self.out.join("log");
        let file = || std::fs::File::options().create(true).append(true).open(&log).map_err(|e| format!("can't write {}: {e}", log.display()));
        write(&log, "")?;
        let mut c = sys::clean(program, &[]);
        c.args(args).current_dir(cwd).envs(home(Some(self.root))).envs(env.iter().copied()).stdin(sys::no_input()).stdout(file()?).stderr(file()?);
        let done = self.wait(&mut c, program)?;
        let said = String::from_utf8_lossy(&std::fs::read(&log).unwrap_or_default()).replace('\r', "");
        let said = if cfg!(windows) { slashes(&said, self.root) } else { said };
        if done { Ok(()) } else { Err(said.chars().take(2000).collect::<String>().trim_end().to_owned()) }
    }

    fn wait(&self, c: &mut Command, program: &str) -> Result<bool, String> {
        let p = sys::start(c, MEMORY_MB).map_err(|e| missing(program, &e))?;
        Ok(p.output(Some(COMPILE)).ok_or_else(|| format!("`{program}` did not finish"))?.status.success())
    }

    /// What a program prints.
    fn ask(&self, program: &str, args: &[&str], cwd: &Path) -> Result<String, String> {
        let o = sys::output(sys::clean(program, &[]).args(args).current_dir(cwd).envs(home(Some(self.root))), MEMORY_MB, Some(COMPILE)).map_err(|e| missing(program, &e))?;
        let o = o.ok_or_else(|| format!("`{program}` did not finish"))?;
        if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).into_owned()) } else { Err(String::from_utf8_lossy(&o.stderr).into_owned()) }
    }
}

/// Names of files in what a compiler says get a `/`, as in all that holdsup prints. Only names in the project, because other text can have
/// a `\` too.
fn slashes(text: &str, root: &Path) -> String {
    let dir = root.display().to_string();
    // Up to a character that no name can have on Windows.
    let end = |s: &str| s.find([':', '*', '?', '"', '<', '>', '|', '\n']).unwrap_or(s.len());
    let mut out = String::new();
    for mut rest in text.split_inclusive('\n') {
        // Some start a line with a name that is relative to the project.
        let (name, after) = rest.split_at(end(rest));
        if root.join(name).is_file() {
            out += &name.replace('\\', "/");
            rest = after;
        }
        while let Some(at) = rest.find(&dir) {
            let (before, name) = rest.split_at(at);
            let (name, after) = name.split_at(dir.len() + end(&name[dir.len()..]));
            out += before;
            out += &name.replace('\\', "/");
            rest = after;
        }
        out += rest;
    }
    out
}

fn missing(program: &str, e: &std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound { format!("`{program}` is not installed") } else { format!("can't start `{program}`: {e}") }
}

fn write(file: &Path, text: &str) -> Result<(), String> {
    std::fs::write(file, text).map_err(|e| format!("can't write {}: {e}", file.display()))
}
fn read(file: &Path) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("can't read {}: {e}", file.display()))
}

/// All files under a folder, in order, without hidden ones and those called `skip`. Links to folders are not followed.
fn walk(dir: &Path, skip: &[&str], each: &mut dyn FnMut(&Path)) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for e in entries {
        let name = e.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || skip.contains(&&*name) {
            continue;
        }
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            walk(&e.path(), skip, each);
        } else if !e.path().is_dir() {
            each(&e.path());
        }
    }
}

/// Text between double quotes, for languages where a backslash protects.
fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// One line for each, as a file of arguments.
fn lines(xs: impl IntoIterator<Item = String>) -> String {
    xs.into_iter().flat_map(|x| [x, "\n".into()]).collect()
}

/// A path as MSBuild reads it in an argument.
fn percent(path: &str) -> String {
    let one = |c: char| match c {
        '%' | '$' | '@' | '\'' | '(' | ')' | ';' | '*' | '?' => format!("%{:02X}", c as u32),
        _ => c.to_string(),
    };
    path.chars().map(one).collect()
}

/// A path as MSBuild reads it in a project file.
fn escaped(path: &str) -> String {
    percent(path).replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}

/// The system splits lists of paths there, and what stands between can't have it in its own name.
const SEPARATOR: char = if cfg!(windows) { ';' } else { ':' };

/// `who` gets such a list with the folder of this project's check in it.
fn no_separator(who: &str, j: &Job) -> Result<(), String> {
    let out = slashed(&j.out);
    if !out.contains(SEPARATOR) {
        return Ok(());
    }
    Err(format!("{who} can't run a program in a folder with `{SEPARATOR}` in its name, because it takes that for two folders: {out}"))
}

fn csharp(j: &Job) -> Result<(), String> {
    no_separator(".NET", j)?;
    // The project's own build settings are not meant for this one.
    for f in ["Directory.Build.props", "Directory.Build.targets", "Directory.Packages.props"] {
        write(&j.out.join(f), "<Project />\n")?;
    }
    // The projects that hold the proof files. Without one, all code in the folder is compiled together with the proofs.
    let project = |f: &String| {
        let inside = Path::new(f).ancestors().skip(1).take_while(|d| d.starts_with(j.root));
        inside.map(|d| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| slashed(&e.path())).filter(|p| p.ends_with(".csproj")).collect::<Vec<_>>()).find(|p| !p.is_empty())
    };
    let projects: BTreeSet<String> = j.files.iter().filter_map(project).flatten().collect();
    let code = if projects.is_empty() {
        let all = escaped(&slashed(j.root));
        format!("<Compile Include=\"{all}/**/*.cs\" Exclude=\"{all}/**/*.proof.cs;{all}/.holdsup/**;{all}/**/bin/**;{all}/**/obj/**\" />\n")
    } else {
        lines(projects.iter().map(|p| format!("<ProjectReference Include=\"{}\" />", escaped(p))))
    };
    let version = j.ask("dotnet", &["--version"], j.root)?;
    let holdsup = escaped(&slashed(j.here));
    let text = format!(
        r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net{}.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>
    <UseAppHost>false</UseAppHost>
    <SatelliteResourceLanguages>en</SatelliteResourceLanguages>
    <StartupObject>Holdsup.Runner</StartupObject>
  </PropertyGroup>
  <ItemGroup>
<Compile Include="{holdsup}/Holdsup.cs;{holdsup}/Runner.cs" />
{}{code}</ItemGroup></Project>
"#,
        version.trim().split('.').next().unwrap_or(""),
        lines(j.files.iter().map(|f| format!("<Compile Include=\"{}\" />", escaped(f)))),
    );
    write(&j.out.join("Runner.csproj"), &text)?;
    // Folders of our own for what lies between, also for the projects that this one needs: a build of the user or another check can use theirs.
    let own = r#"<Project>
  <PropertyGroup>
    <DefaultItemExcludes>$(DefaultItemExcludes);obj/**</DefaultItemExcludes>
    <DefaultItemExcludes Condition="'$(BaseIntermediateOutputPath)' != ''">$(DefaultItemExcludes);$(BaseIntermediateOutputPath)/**</DefaultItemExcludes>
    <UseArtifactsOutput>false</UseArtifactsOutput>
    <BaseIntermediateOutputPath>$([MSBuild]::Escape($(MSBuildThisFileDirectory)))obj/$(MSBuildProjectName)-$([MSBuild]::StableStringHash($(MSBuildProjectFullPath)))/</BaseIntermediateOutputPath>
  </PropertyGroup>
</Project>
"#;
    write(&j.out.join("Own.props"), own)?;
    let own = format!("-p:CustomAfterDirectoryBuildProps={}", percent(&j.made("Own.props")));
    // Otherwise it goes by the times of files. Warnings would hide the error: there is one for each use of a type that the project's tests have
    // from holdsup's package.
    let args = ["build", &j.made("Runner.csproj"), "--no-incremental", "-v", "quiet", "-clp:ErrorsOnly;NoSummary", "-nodeReuse:false", "-p:UseSharedCompilation=false", &own, "-o", &percent(&j.made("bin"))];
    j.run("dotnet", &args, j.root, &[("DOTNET_CLI_TELEMETRY_OPTOUT", "1"), ("DOTNET_NOLOGO", "1")])
}

fn dart(j: &Job) -> Result<(), String> {
    let (prepare, here, root, out) = (slashed(&j.here.join("prepare.dart")), slashed(j.here), slashed(j.root), slashed(&j.out));
    let args: Vec<&str> = [&prepare, &here, &root, &out].into_iter().chain(j.files).map(String::as_str).collect();
    j.run("dart", &args, j.root, &[])?;
    j.run("dart", &["compile", "kernel", &format!("--packages={}", j.made("package_config.json")), "-o", &j.made("app.dill"), &j.made("main.dart")], j.root, &[])
}

fn elixir(j: &Job) -> Result<(), String> {
    if j.root.join("mix.exs").exists() { j.run("mix", &["compile", "--force"], j.root, &[("MIX_ENV", "dev")]) } else { Ok(()) }
}

/// GHC finds the project's modules from the proof files. It looks in the project, in its `src`, and next to the proof files.
// ponytail: only the packages that GHC can see without cabal or stack.
fn haskell(j: &Job) -> Result<(), String> {
    let root = slashed(j.root);
    let mut places = vec![root.clone(), format!("{root}/src")];
    let (mut imports, mut proofs) = (String::new(), vec![]);
    for f in j.files {
        let name = |l: &str| l.strip_prefix("module ").map(|r| r.trim_start_matches(' ').chars().take_while(|c| c.is_ascii_alphanumeric() || "_.".contains(*c)).collect::<String>());
        let module = read(Path::new(f))?.lines().find_map(name).filter(|m| !m.is_empty());
        let module = module.ok_or_else(|| format!("{f} needs a first line such as: module DiscountProof where"))?;
        let inside = format!("/{}.hs", module.replace('.', "/"));
        places.push(f.strip_suffix(&inside).unwrap_or(f).to_owned());
        imports += &format!("import qualified {module}\n");
        proofs.push(format!("({}, {module}.contracts)", quoted(f)));
    }
    // GHC would look in two folders.
    if let Some(p) = places.iter().find(|p| p.contains(SEPARATOR)) {
        return Err(format!("GHC can't look for modules in a folder with `{SEPARATOR}` in its name: {p}"));
    }
    let main = j.out.join("Main.hs");
    write(&main, &format!("module Main where\nimport qualified Holdsup\n{imports}main :: IO ()\nmain = Holdsup.run [{}]\n", proofs.join(", ")))?;
    let search: Vec<String> = [slashed(j.here)].iter().chain(&places).map(|p| format!("-i{p}")).collect();
    let search: Vec<&str> = search.iter().map(String::as_str).collect();
    // GHC takes the first file it finds for a module, so with two of them the contracts could be about the wrong one.
    j.run("ghc", &[&["-v0", "-M", "-dep-suffix", "", "-dep-makefile", "modules", "-outputdir", "made"], &search[..], &["Main.hs"]].concat(), &j.out, &[])?;
    let needed = read(&j.out.join("modules"))?.replace('\\', "/");
    let modules: BTreeSet<&str> = needed.lines().filter_map(|l| l.strip_prefix("made/")?.split_once(".o : ").map(|m| m.0)).filter(|m| *m != "Main").collect();
    let places: BTreeSet<String> = places.into_iter().collect();
    for m in modules {
        let found: Vec<String> = places.iter().map(|p| format!("{p}/{m}.hs")).filter(|f| Path::new(f).is_file()).collect();
        if found.len() > 1 {
            return Err(format!("there are two files for one module. Rename one, or check them one at a time, each in its own package:\n  {}", found.join("\n  ")));
        }
    }
    // Without a limit, endless recursion could take all memory.
    j.run("ghc", &[&["-v0", "-fforce-recomp", "-outputdir", &j.made("made")], &search[..], &["-with-rtsopts=-M1g -K256m", &slashed(&main), "-o", &slashed(&j.app())]].concat(), j.root, &[])
}

/// The jar files that the project's code needs. The library for tests fills this in from where the tests get theirs. Folders are left out: build
/// tools have the classes of the project itself there, perhaps old ones.
fn jars() -> Vec<PathBuf> {
    std::env::split_paths(&std::env::var_os("HOLDSUP_CLASSPATH").unwrap_or_default()).filter(|p| p.is_file()).collect()
}

/// Tells a compiler about them. An empty class path would be the folder that it runs in.
fn with_jars() -> Result<Vec<String>, String> {
    let all = jars();
    if all.is_empty() { Ok(vec![]) } else { Ok(vec!["-classpath".into(), joined(&all)?]) }
}

fn joined(path: &[PathBuf]) -> Result<String, String> {
    let all = std::env::join_paths(path).map_err(|e| e.to_string())?;
    Ok(all.to_string_lossy().into_owned())
}

/// All Kotlin code of the project is compiled together with the proof files that were asked for.
// ponytail: no plugins for the compiler, such as the one for serialization, and no Java code.
fn kotlin(j: &Job) -> Result<(), String> {
    no_separator("Java", j)?;
    // What was just made comes first, so no jar file can take its place.
    write(&j.out.join("classpath"), &joined(&[vec![j.out.join("app.jar")], jars()].concat())?)?;
    let all = [j.sources(&["build", "test"], &[".kt"], &[".proof.kt"]), j.own(".kt")].concat();
    write(&j.out.join("arguments"), &lines(with_jars()?.iter().chain(&all).map(|f| quoted(f))))?;
    j.run("kotlinc", &["-nowarn", "-include-runtime", "-d", &j.near("app.jar"), &format!("@{}", j.near("arguments"))], j.root, &[])
}

/// The same for Scala.
fn scala(j: &Job) -> Result<(), String> {
    no_separator("Java", j)?;
    // Scala's own library is next to the compiler.
    let compiler = sys::find("scalac").ok_or("`scalac` is not installed")?;
    let home = sys::real(&compiler).unwrap_or(compiler).ancestors().nth(2).map(Path::to_path_buf).unwrap_or_default();
    let mut path = vec![j.out.join("app.jar")];
    walk(&home, &[], &mut |f| {
        let name = f.file_name().unwrap_or_default().to_string_lossy();
        if name.ends_with(".jar") && (name.starts_with("scala3-library_3-") || name.starts_with("scala-library-")) {
            path.push(f.to_owned());
        }
    });
    if path.len() == 1 {
        return Err(format!("can't find the jar files of Scala's library in {}", home.display()));
    }
    path.extend(jars());
    write(&j.out.join("classpath"), &joined(&path)?)?;
    let all = [j.sources(&["target", "test"], &[".scala"], &[".proof.scala"]), j.own(".scala")].concat();
    // As in a shell: a double quote is written between single quotes.
    write(&j.out.join("arguments"), &lines(with_jars()?.iter().chain(&all).map(|f| format!("\"{}\"", f.replace('"', "\"'\"'\"")))))?;
    j.run("scalac", &["-nowarn", "-color", "never", "-d", &j.near("app.jar"), &format!("@{}", j.near("arguments"))], j.root, &[])
}

/// The same for OCaml.
// ponytail: one flat set of modules. Dune's wrapped modules would need dune.
fn ocaml(j: &Job) -> Result<(), String> {
    // Packages that the project's code needs. A program can't tell which ones it was made with, so the user names them. holdsup itself is here.
    let set = std::env::var_os("HOLDSUP_PACKAGES").unwrap_or_default().to_string_lossy().into_owned();
    let packages: Vec<&str> = set.split([',', ' ']).filter(|p| !p.is_empty() && *p != "holdsup").collect();
    let fine = |p: &str| !p.starts_with('-') && p.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
    if let Some(p) = packages.iter().find(|p| !fine(p)) {
        return Err(format!("HOLDSUP_PACKAGES has {p:?}, which can't be the name of a package"));
    }
    // OCaml asks `cygpath` where the libraries of its C compiler are. Git for Windows has one, too, but only the one next to the compiler knows.
    let near = sys::find("x86_64-w64-mingw32-gcc").filter(|_| cfg!(windows)).and_then(|c| Some(c.parent()?.to_owned()));
    let path = near.map(|d| joined(&[vec![d], std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect()].concat())).transpose()?;
    let env: Vec<(&str, &str)> = path.iter().map(|p| ("PATH", p.as_str())).collect();
    let src = j.out.join("src");
    std::fs::create_dir_all(&src).map_err(|e| e.to_string())?;
    let own = ["holdsup.ml", "holdsup.mli"].map(|f| slashed(&j.here.join(f)));
    let all = [j.sources(&["_build", "_opam", "test"], &[".ml", ".mli"], &["_proof.ml"]), own.to_vec()].concat();
    let mut names = Vec::new();
    for f in &all {
        let name = f.rsplit('/').next().unwrap_or(f);
        if names.contains(&name) {
            return Err(format!("there are two files called {name}, and OCaml can't have two modules with one name"));
        }
        names.push(name);
        // Messages and positions are about the original.
        // Such a line can't have a double quote in the name: holdsup.ml turns \x01 back into one.
        let mut text = format!("# 1 \"{}\"\n", f.replace('"', "\x01")).into_bytes();
        // So that contracts know which file they are in.
        if name.ends_with(".ml") && *f != own[0] {
            text.splice(..0, format!("let () = Holdsup.start_of \"{}\";;\n", f.replace('\\', "\\\\").replace('"', "\\\"")).into_bytes());
        }
        text.extend(std::fs::read(f).map_err(|e| format!("can't read {f}: {e}"))?);
        std::fs::write(src.join(name), text).map_err(|e| e.to_string())?;
    }
    std::fs::copy(j.here.join("runner.ml"), src.join("runner.ml")).map_err(|e| e.to_string())?;
    // Only the files of this time: the folder can have older ones.
    let sorted = j.ask("ocamldep", &[&["-sort"], &names[..]].concat(), &src)?;
    let sorted: Vec<&str> = sorted.split_whitespace().collect();
    let (app, all) = (slashed(&j.app()), [&["unix", "str"], &packages[..]].concat().join(","));
    let rest = [&["-g", "-w", "-a"], &sorted[..], &["runner.ml", "-o", &app]].concat();
    if packages.is_empty() {
        return j.run("ocamlopt", &[&["-I", "+unix", "-I", "+str", "unix.cmxa", "str.cmxa"], &rest[..]].concat(), &src, &env);
    }
    // Where else packages are.
    let path = std::env::var("OCAMLPATH").ok();
    let path = [path.iter().map(|p| ("OCAMLPATH", p.as_str())).collect(), env].concat();
    j.run("ocamlfind", &[&["ocamlopt", "-package", &all, "-linkpkg"], &rest[..]].concat(), &src, &path)
}

/// The type in a line such as `public enum DiscountProof: Proof {`.
fn swift_proof(line: &str) -> Option<&str> {
    // Only words such as `public` and `final` can be in front.
    let after = |word: &'static str| line.match_indices(word).filter(|(i, _)| line[..*i].chars().all(|c| c.is_ascii_lowercase() || c == ' ')).map(move |(i, _)| &line[i + word.len()..]);
    ["enum ", "struct ", "class "].into_iter().flat_map(after).find_map(|rest| {
        let rest = rest.trim_start_matches(' ');
        let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|e| *e > 0)?;
        rest[end..].trim_start_matches(' ').strip_prefix(':')?.trim_start_matches(' ').strip_prefix("Proof")?.trim_start_matches(' ').strip_prefix('{')?;
        Some(&rest[..end])
    })
}

/// All Swift code of the project is compiled together with the proof files that were asked for.
// ponytail: no packages. A project that needs them would have to give its search paths.
fn swift(j: &Job) -> Result<(), String> {
    let mut proofs = Vec::new();
    for f in j.files {
        let text = read(Path::new(f))?;
        let before = proofs.len();
        proofs.extend(text.lines().filter_map(swift_proof).map(|p| format!("{p}.self")));
        if proofs.len() == before {
            return Err(format!("{f} needs a type that is a Proof: enum DiscountProof: Proof {{ static func contracts() {{ ... }} }}"));
        }
    }
    write(&j.out.join("main.swift"), &format!("import Holdsup\nrun(root: CommandLine.arguments[1], [{}])\n", proofs.join(", ")))?;
    let all = j.sources(&["Tests", "build"], &[".swift"], &[".proof.swift", "main.swift", "Package.swift"]);
    // Swift reads this file as Windows' programs read their arguments, or as a shell does.
    let escape = |f: &String| if cfg!(windows) { format!("\"{f}\"") } else { f.chars().flat_map(|c| "\\\"' ".contains(c).then_some('\\').into_iter().chain([c])).collect::<String>() };
    write(&j.out.join("arguments"), &lines(all.iter().map(escape)))?;
    // On Windows, Swift only finds its own libraries through this.
    let sdk = std::env::var("SDKROOT").ok().filter(|_| cfg!(windows));
    let env: Vec<(&str, &str)> = sdk.iter().map(|s| ("SDKROOT", s.as_str())).collect();
    let mut own: Vec<String> = Vec::new();
    walk(&j.here.join("Sources/Holdsup"), &[], &mut |f| own.push(slashed(f)));
    let own: Vec<&str> = own.iter().map(String::as_str).collect();
    j.run("swiftc", &[&["-parse-as-library", "-wmo", "-emit-module", "-emit-object", "-module-name", "Holdsup", "-o", "Holdsup.o"], &own[..]].concat(), &j.out, &env)?;
    let arguments = format!("@{}", j.made("arguments"));
    j.run("swiftc", &["-suppress-warnings", "-module-name", "App", "-I", ".", "-o", &slashed(&j.app()), "main.swift", &arguments, "Holdsup.o"], &j.out, &env)
}

/// The project is one module, seen through a link, so that proof files can import code anywhere in it.
fn zig(j: &Job) -> Result<(), String> {
    let link = j.out.join("project");
    if sys::real(&link).ok() != sys::real(j.root).ok() {
        sys::link_folder(j.root, &link).map_err(|e| format!("can't make the link {}: {e}", link.display()))?;
    }
    let root = format!("{}/", before(&slashed(j.root)));
    let import = |f: &String| {
        let name = quoted(f.strip_prefix(&root).unwrap_or(f));
        let inside = quoted(&format!("project/{}", f.strip_prefix(&root).unwrap_or(f)));
        format!("        .{{ {name}, @import({inside}), @embedFile({inside}) }},")
    };
    let text = format!(
        "const std = @import(\"std\");\npub const panic = std.debug.simple_panic;\npub const std_options: std.Options = .{{ .enable_segfault_handler = false }};\n\
         pub fn main(init: std.process.Init) !void {{\n    try @import(\"holdsup\").run(init, .{{\n{}    }});\n}}\n",
        lines(j.files.iter().map(import))
    );
    write(&j.out.join("main.zig"), &text)?;
    let args = [
        "build-exe", "--color", "off", "-fstrip", "--cache-dir", &j.made("cache"), &format!("-femit-bin={}", slashed(&j.app())), "--dep", "holdsup",
        &format!("-Mroot={}", j.made("main.zig")), &format!("-Mholdsup={}", slashed(&j.here.join("holdsup.zig"))),
    ];
    j.run("zig", &args, j.root, &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_in_a_project_file() {
        assert_eq!(escaped("/a%b/$(x);*?@'&<é"), "/a%25b/%24%28x%29%3B%2A%3F%40%27&amp;&lt;é");
    }

    #[test]
    fn names_of_files_in_messages() {
        let root = std::env::temp_dir().join(format!("holdsup-slashes-{}", std::process::id()));
        std::fs::create_dir_all(root.join("bad")).unwrap();
        // On Linux, this is one name.
        std::fs::write(root.join("bad\\a.kt"), "").unwrap();
        let r = root.display();
        let said = slashes(&format!("bad\\a.kt:1:2: '\\n'\n{r}\\b\\c.cs(1,9): x\\y [{r}\\d.csproj]\ngone\\a.kt:1"), &root);
        std::fs::remove_dir_all(&root).unwrap();
        let r = r.to_string().replace('\\', "/");
        assert_eq!(said, format!("bad/a.kt:1:2: '\\n'\n{r}/b/c.cs(1,9): x\\y [{r}/d.csproj]\ngone\\a.kt:1"));
    }

    #[test]
    fn projects_that_are_a_whole_drive() {
        assert_eq!(["/a b", "C:/a", "C:/", "/"].map(before), ["/a b", "C:/a", "C:", ""]);
    }

    #[test]
    fn types_that_are_proofs() {
        for (line, name) in [
            ("enum A: Proof {", Some("A")),
            ("public final class  B_1 :Proof{ // x", Some("B_1")),
            ("struct C: Proof, Other {", None),
            ("// enum D: Proof {", None),
            ("enum E {", None),
            ("enum enum : Proof {", Some("enum")),
        ] {
            assert_eq!(swift_proof(line), name, "{line}");
        }
    }

    /// Code can be in folders with any name, and behind links. An old program would hide that it has changed.
    #[test]
    fn nothing_from_an_earlier_check_is_used() {
        let root = std::env::temp_dir().join(format!("holdsup-launch-{}", std::process::id()));
        std::fs::create_dir_all(root.join("deps")).unwrap();
        std::fs::write(root.join("deps/code"), "1").unwrap();
        let j = Job { here: &root, root: &root, out: root.join(".holdsup/x"), files: &[] };
        let compile = |j: &Job| write(&j.app(), &read(&j.root.join("deps/code"))?);
        j.build(compile).unwrap();
        std::fs::write(root.join("deps/code"), "2").unwrap();
        j.build(compile).unwrap();
        assert_eq!(read(&j.app()).unwrap(), "2");
        // A compiler that makes nothing and says nothing.
        j.build(|_| Ok(())).unwrap();
        assert!(!j.app().exists());
        // Another check has to wait.
        assert!(matches!(File::create(j.out.join("lock")).unwrap().try_lock(), Err(TryLockError::WouldBlock)));
        // On Windows, the lock is in the way.
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    #[cfg(windows)]
    fn a_runner_that_was_just_ended_is_not_in_the_way() {
        let root = std::env::temp_dir().join(format!("holdsup-running-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let j = Job { here: &root, root: &root, out: root.join("x"), files: &[] };
        let compile = |j: &Job| std::fs::copy(sys::find("cmd").unwrap(), j.app()).map(|_| ()).map_err(|e| e.to_string());
        j.build(compile).unwrap();
        let mut running = Command::new(j.app()).args(["/c", "pause"]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).spawn().unwrap();
        assert!(std::fs::remove_file(j.app()).is_err(), "then this test shows nothing");
        let ends = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            running.kill().unwrap();
            running.wait().unwrap();
        });
        j.build(compile).unwrap();
        ends.join().unwrap();
        let _ = std::fs::remove_dir_all(&root);
    }
}
