//! Runs the checks, and describes the contracts that were checked in a form that can be saved and compared.

use crate::langs::{self, Language, Problem, Project};
use engine::{Options, Report, report::rule_ids, runner::Runner};
use serde_json::{Map, Value as Json, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub type Found = Vec<(&'static Language, Vec<PathBuf>)>;

#[derive(Default)]
pub struct Work {
    pub reports: Vec<Report>,
    pub errors: Vec<Problem>,
    /// Everything that decides how strong each contract is, by its id.
    pub contracts: Map<String, Json>,
    /// Proof files whose rules holdsup can't read, with a fingerprint of their text.
    pub files: Map<String, Json>,
}

pub struct Settings {
    pub root: PathBuf,
    pub timeout: Option<Duration>,
    pub inputs: Option<usize>,
    pub debug: bool,
    /// Also run functions that holdsup can't read.
    pub try_unread: bool,
    /// Reuse answers of the solver from earlier runs. Never for the gate or the lock.
    pub cache: bool,
    /// cvc5 has to agree with everything that Z3 proves.
    pub two_solvers: bool,
    /// Only check what differs from this commit.
    pub changed: Option<String>,
}

impl Settings {
    pub fn solver(&self) -> Result<smt::solve::Solver, String> {
        let dump = self.debug.then(|| self.root.join(".holdsup/debug"));
        if let Some(d) = &dump {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        let z3 = langs::z3();
        smt::solve::Solver::version(&z3).map_err(|e| format!("can't start the solver: {e}"))?;
        let cache = |solver: &Path| if self.cache { cache_dir().map(|d| smt::solve::Cache::new(d.join("solver"), solver)).transpose() } else { Ok(None) };
        let second = if self.two_solvers {
            let cvc5 = langs::cvc5();
            smt::solve::Second::version(&cvc5).map_err(|e| format!("can't start the second solver: {e}"))?;
            Some(smt::solve::Second { cache: cache(&cvc5)?, cvc5 })
        } else {
            None
        };
        Ok(smt::solve::Solver { cache: cache(&z3)?, z3, memory_mb: 2048, dump, second })
    }
}

/// In the user's own folder and not in the project, where a pull request could bring entries along.
pub fn cache_dir() -> Option<PathBuf> {
    let set = |k: &str| std::env::var_os(k).map(PathBuf::from).filter(|p| p.is_absolute());
    let base = set("XDG_CACHE_HOME").or_else(|| set("LOCALAPPDATA")).or_else(|| std::env::home_dir().filter(|h| h.is_absolute()).map(|h| h.join(".cache")))?;
    Some(base.join("holdsup"))
}

/// Whether an edit of this file can only matter to those who read it. Settings can change what any other file means.
fn is_plain(name: &Path) -> bool {
    let code = ["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs", "py", "go", "md"];
    name.extension().is_some_and(|e| code.iter().any(|c| e == *c)) && name.file_stem().is_some_and(|n| n != "__init__" && n != "conftest")
}

/// Runs git in the project, and returns the parts of its answer, which end with a zero byte.
fn git(root: &Path, args: &[&str]) -> Result<Vec<PathBuf>, String> {
    let out = sys::run(sys::command("git").arg("-C").arg(root).args(args)).map_err(|e| format!("can't run git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git can't list the changes: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).split('\0').filter(|s| !s.is_empty()).map(PathBuf::from).collect())
}

/// The commit that a name such as `main` stands for.
pub struct Base {
    pub commit: String,
    /// Its full name, such as `refs/heads/main`.
    pub name: String,
}

/// Finds the commit that `base` names. If a branch and a tag have the same name, git takes the tag and only prints a warning. So anyone who
/// can push a tag could choose what a change is compared with.
pub fn base(root: &Path, base: &str) -> Result<Base, String> {
    let ask = |args: &[&str]| -> Result<String, String> {
        let out = sys::run(sys::command("git").arg("-C").arg(root).args(args)).map_err(|e| format!("can't run git: {e}"))?;
        Ok(if out.status.success() { String::from_utf8_lossy(&out.stdout).trim().to_owned() } else { String::new() })
    };
    let commit = |name: &str| ask(&["rev-parse", "--verify", "--quiet", "--end-of-options", &format!("{name}^{{commit}}")]);
    // `main~2` and `main@{1}` begin with a name, too.
    let end = [base.find(['^', '~', ':']), base.find("@{")].into_iter().flatten().min().unwrap_or(base.len());
    let (name, rest) = base.split_at(end);
    let mut found: Vec<(String, String)> = Vec::new();
    if !["", "HEAD", "@"].contains(&name) && !name.starts_with("refs/") {
        let mut all = ["refs/", "refs/tags/", "refs/heads/", "refs/remotes/"].map(|p| format!("{p}{name}")).to_vec();
        all.push(format!("refs/remotes/{name}/HEAD"));
        let listed = ask(&[&["for-each-ref", "--format=%(refname)"][..], &all.iter().map(String::as_str).collect::<Vec<_>>()].concat())?;
        for r in listed.lines().filter(|l| all.iter().any(|a| a == l)) {
            found.push((r.to_owned(), commit(r)?));
        }
        // The start of a commit's own name. With fewer letters, it is more likely a word.
        if !found.is_empty() && name.len() >= 7 && name.chars().all(|c| c.is_ascii_hexdigit()) {
            found.extend(ask(&["rev-parse", &format!("--disambiguate={name}")])?.lines().map(|c| (c.to_owned(), c.to_owned())));
        }
    }
    if found.iter().any(|f| f.1 != found[0].1) {
        let all: Vec<String> = found.iter().map(|f| format!("`{}`", f.0)).collect();
        return Err(format!("`{base}` can mean {}, which are different commits. Say which one, by its full name", all.join(" or ")));
    }
    let name = found.first().map_or(base.to_owned(), |f| format!("{}{rest}", f.0));
    let commit = commit(&name)?;
    if commit.is_empty() {
        return Err(format!("git knows no commit `{base}`. In CI, fetch the base branch first"));
    }
    Ok(Base { commit, name })
}

/// What is different from a commit, as paths in the repository.
pub struct Changes {
    pub top: PathBuf,
    /// Files that were there and still are.
    edited: Vec<PathBuf>,
    /// These, and the ones that came or went.
    pub names: Vec<PathBuf>,
    tracked: Vec<PathBuf>,
}

impl Changes {
    /// All files that git has here.
    pub fn files(&self) -> impl Iterator<Item = &PathBuf> {
        self.tracked.iter()
    }
}

pub fn changes(root: &Path, commit: &str) -> Result<Changes, String> {
    let git = |args: &[&str]| git(root, args);
    let top = git(&["rev-parse", "--show-toplevel"])?.pop().ok_or("this is not a git repository")?;
    let top = PathBuf::from(top.to_string_lossy().trim_end());
    let mut edited = git(&["diff", "--name-only", "--no-relative", "--ignore-submodules=none", "--no-renames", "--diff-filter=M", "-z", commit, "--"])?;
    let mut names = git(&["diff", "--name-only", "--no-relative", "--ignore-submodules=none", "--no-renames", "-z", commit, "--"])?;
    names.extend(git(&["ls-files", "--others", "--exclude-standard", "--full-name", "-z", "--", ":/"])?);
    // Somebody can tell git to leave a file alone (`update-index --skip-worktree` or `--assume-unchanged`). It then says nothing about
    // changes, so such a file counts as edited. One that a sparse checkout leaves out isn't there.
    let tracked: Vec<(char, PathBuf)> = git(&["ls-files", "-v", "--full-name", "-z", "--", ":/"])?
        .into_iter()
        .filter_map(|l| {
            let l = l.to_str()?;
            Some((l.chars().next()?, PathBuf::from(l.get(2..)?)))
        })
        .collect();
    let silent = tracked.iter().filter(|(tag, f)| (*tag == 'S' || tag.is_lowercase()) && top.join(f).exists()).map(|(_, f)| f.clone());
    edited.extend(silent.clone());
    names.extend(silent);
    Ok(Changes { top, edited, names, tracked: tracked.into_iter().map(|(_, f)| f).collect() })
}

/// Keeps the proof files that a change since `base` can affect. Also returns how many were left out.
pub fn only_changed(found: Found, set: &Settings, since: &str) -> Result<(Found, usize), String> {
    let root = &set.root;
    let Changes { top, edited, names, tracked } = changes(root, &base(root, since)?.commit)?;
    // A file that came or went can also change which file an import means.
    let everything = names.iter().any(|n| !(is_plain(n) && (edited.contains(n) || langs::is_proof(n))));
    // A file that is gone has no real path. Its folder still has one.
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.parent().and_then(|d| d.canonicalize().ok()).unwrap_or_default().join(p.file_name().unwrap_or_default()));
    let real_set = |names: &[PathBuf]| -> std::collections::HashSet<PathBuf> { names.iter().map(|n| real(&top.join(n))).collect() };
    let changed = real_set(&names);
    // Git says nothing about changes of files that it doesn't know, or that lie outside of the repository. Installed packages change with
    // their lock file, and Go keeps them in `pkg/mod` with their version. holdsup's own files are no part of the project.
    let known = real_set(&tracked);
    let top = real(&top);
    let own = real(&langs::home().join("frontends"));
    let installed = |f: &Path| {
        let parts: Vec<_> = f.components().map(|c| c.as_os_str()).collect();
        parts.iter().any(|c| ["node_modules", "site-packages", "dist-packages"].iter().any(|d| c == d)) || (!f.starts_with(&top) && parts.windows(2).any(|w| w[0] == "pkg" && w[1] == "mod"))
    };
    let unknown = |f: &Path| !known.contains(f) && !installed(f) && (f.starts_with(&top) || !f.starts_with(&own));
    let mut left_out = 0;
    let mut out = Vec::new();
    for (lang, files) in found {
        let before = files.len();
        let kept: Vec<PathBuf> = if everything || lang.frontend.is_empty() {
            // Nobody tells us which files these use.
            files
        } else {
            // ponytail: starts the frontend once for each proof file. Let it report sources per contract if that gets slow.
            let mut kept = Vec::new();
            for f in files {
                let p = lang.read(root, std::slice::from_ref(&f), set.timeout)?;
                // A file that can't be read, or that needs one that is gone, is worth a look too.
                let refused = p.module.contracts.iter().any(|c| c.function.is_err());
                if !p.errors.is_empty() || refused || p.sources.is_empty() || p.sources.iter().chain([&f]).map(|s| real(&root.join(s))).any(|s| changed.contains(&s) || unknown(&s)) {
                    kept.push(f);
                }
            }
            kept
        };
        left_out += before - kept.len();
        if !kept.is_empty() {
            out.push((lang, kept));
        }
    }
    Ok((out, left_out))
}

/// Checks files of a language whose proofs another verifier does. `None` for any other.
pub fn outside(lang: &langs::Language, files: &[PathBuf], s: &backends::Settings) -> Option<(Vec<Report>, Vec<backends::Problem>)> {
    if lang.dir == "rust" { Some(backend_kani::check(files, s)) } else { backends::check(lang.dir, files, s) }
}

pub fn run(found: Found, set: &Settings) -> Result<Work, String> {
    let mut w = Work::default();
    let backend = backends::Settings { root: &set.root, home: &langs::home(), inputs: set.inputs.unwrap_or(60), timeout: set.timeout, visit: None };
    for (lang, files) in found {
        let before = (w.reports.len(), w.errors.len());
        if set.two_solvers && ["rust", "c", "java"].contains(&lang.dir) {
            return Err(format!("--two-solvers can't be used for {}, because another verifier does those proofs. Name the files to check, or use --language", lang.name));
        }
        if lang.frontend.is_empty() {
            for f in &files {
                let text = std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))?;
                w.files.insert(shown(&set.root, f), json!(hash(&text)));
                if lang.dir == "c" {
                    for (f, text) in included(f, &set.root) {
                        w.files.insert(shown(&set.root, &f), json!(hash(&text)));
                    }
                }
            }
        }
        let done = outside(lang, &files, &backend);
        if let Some((r, problems)) = done {
            w.reports.extend(r);
            w.errors.extend(problems.into_iter().map(|p| Problem { file: p.file, line: p.line, message: p.message }));
        } else if lang.frontend.is_empty() {
            // In these, what one file defines replaces a function of the same name from another, and nobody says so. So each proof
            // file gets a process of its own. The others refuse two of a name.
            let together = if matches!(lang.dir, "ruby" | "php" | "lua" | "perl" | "r" | "julia" | "elixir") { 1 } else { files.len().max(1) };
            let mut reports = Vec::new();
            for files in files.chunks(together) {
                let (contracts, mut runner) = lang.describe(&set.root, files, set.timeout)?;
                reports.extend(engine::test_program(&contracts, &mut runner, set.inputs.unwrap_or(1000), 1));
            }
            for reason in reports.iter_mut().filter(|r| r.verdict == engine::Verdict::Unknown).filter_map(|r| r.reason.as_mut()).filter(|r| r.contains("did not finish in time")) {
                *reason += &format!(". The limit was {} seconds, and `--timeout` can raise it", langs::patience(set.timeout).as_secs());
            }
            w.reports.extend(reports);
        } else {
            let options = Options { solver: set.solver()?, timeout: set.timeout, samples: 200, agreement: 40, exhaustive: 100_000, try_unread: if set.try_unread { set.inputs.unwrap_or(1000) } else { 0 } };
            let p = lang.read(&set.root, &files, set.timeout)?;
            if set.debug {
                eprintln!("{:#}", p.raw);
            }
            // Before any project code runs, so that it can't have a say in it.
            w.contracts.extend(describe(&p, &set.root));
            let mut runner = Runner::new(p.runner);
            w.reports.extend(engine::check_module(&p.module, &options, &mut runner, &|_| true));
            w.errors.extend(p.errors);
        }
        // One reason why nothing at all could be read is enough. That is an error too.
        if w.reports.len() == before.0 && w.errors.len() > before.1 {
            continue;
        }
        let named = named(&set.root, w.reports.iter().map(|r| r.contract.as_str()), &w.errors);
        // Proof files can load others with contracts, which don't have such names.
        if let Ok(root) = sys::real(&set.root)
            && lang.frontend.is_empty()
        {
            let own: Vec<PathBuf> = files.iter().filter_map(|f| sys::real(f).ok()).collect();
            for f in named.iter().filter(|f| f.starts_with(&root) && f.is_file() && !own.contains(f)) {
                w.files.insert(shown(&root, f), json!(hash(&std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))?)));
            }
        }
        let unfound = unfound(&set.root, lang, &files, &named, &w.errors);
        w.errors.extend(unfound);
    }
    for same in w.reports.chunk_by_mut(|a, b| a.contract == b.contract) {
        let ids = rule_ids(same.iter().map(|r| r.rule.as_str()));
        same.iter_mut().zip(ids).for_each(|(r, id)| r.id = format!("{}/{id}", r.contract));
    }
    Ok(w)
}

/// The files that have the contracts and mistakes that were found. Readers write paths in different ways, so these are the real ones.
pub fn named<'a>(root: &'a Path, contracts: impl Iterator<Item = &'a str>, errors: &'a [Problem]) -> std::collections::HashSet<PathBuf> {
    let ids: std::collections::HashSet<&str> = contracts.flat_map(|c| c.match_indices('#').map(move |(i, _)| &c[..i])).collect();
    ids.into_iter().chain(errors.iter().map(|e| e.file.as_str())).filter_map(|n| sys::real(&root.join(n)).ok()).collect()
}

/// The proof files of which nothing is known. A reader that doesn't recognize a contract must not make it go missing.
pub fn unfound(root: &Path, lang: &Language, files: &[PathBuf], named: &std::collections::HashSet<PathBuf>, errors: &[Problem]) -> Vec<Problem> {
    // Go reads no file of a package that has a mistake, so the mistake is all that there is to say about its folder.
    let broken: Vec<PathBuf> = errors.iter().filter(|_| lang.dir == "go").filter_map(|e| sys::real(&root.join(&e.file)).ok()?.parent().map(Path::to_owned)).collect();
    let message = "holdsup found no contract in this file, so nothing in it was checked. Import `contract` from holdsup by name and call it directly at the top level. A file without contracts needs another name";
    let missed = files.iter().filter(|f| sys::real(f).map_or(true, |f| !named.contains(&f) && !broken.iter().any(|d| f.parent() == Some(d))));
    missed.map(|f| Problem { file: shown(root, f), line: 1, message: message.into() }).collect()
}

/// The project's files that a proof file in C or C++ includes, and that have contracts or parts of one.
// ponytail: goes by the lines, also by ones in a comment or an `#if`. A name that a macro makes is not found.
fn included(proof: &Path, root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let read = |f: &Path| std::fs::read(f).map(|t| (String::from_utf8_lossy(&t).replace("\r\n", "\n").replace("\\\n", " "), t));
    let Ok((text, _)) = read(proof) else { return vec![] };
    let next_to = |f: &Path| f.parent().unwrap_or(root).to_owned();
    // `// holdsup: -Iinclude`
    let more: Vec<PathBuf> = text.lines().filter(|l| l.contains("holdsup:")).flat_map(str::split_whitespace).filter_map(|w| w.strip_prefix("-I")).map(|d| next_to(proof).join(d)).collect();
    let Ok(top) = sys::real(root) else { return vec![] };
    let (mut seen, mut left, mut out) = (vec![sys::real(proof).unwrap_or_default()], vec![(next_to(proof), text)], vec![]);
    while let Some((dir, text)) = left.pop() {
        for line in text.lines().filter(|l| l.contains("include")) {
            let name = line.split_once("include").and_then(|x| x.1.split(['"', '<', '>']).nth(1)).unwrap_or("");
            // An empty name would be the folder.
            let Some(f) = [&dir].into_iter().chain(&more).filter_map(|d| sys::real(&d.join(name)).ok()).find(|f| f.is_file() && f.starts_with(&top)) else { continue };
            if seen.contains(&f) {
                continue;
            }
            seen.push(f.clone());
            let Ok((text, bytes)) = read(&f) else { continue };
            left.push((next_to(&f), text.clone()));
            let used = |word: &str| text.match_indices(word).filter(|(i, _)| !text[..*i].ends_with(|c: char| c.is_alphanumeric() || c == '_')).filter_map(|(i, _)| text[i + word.len()..].trim_start().strip_prefix('(')).any(|r| !["INT", "DOUBLE"].contains(&word) || r.split(')').next().is_some_and(|r| r.contains(',')));
            if ["CONTRACT", "REQUIRES", "ENSURES", "INT", "INTS", "DOUBLE", "DOUBLES"].iter().any(|w| used(w)) {
                out.push((f, bytes));
            }
        }
    }
    out.into_iter().map(|(f, t)| (root.join(f.strip_prefix(&top).unwrap_or(&f)), t)).collect()
}

/// The fingerprint of a text file. It is the same if Git gave the file the line ends of Windows.
pub fn hash(text: &[u8]) -> String {
    hex(&Sha256::digest(sys::unix_lines(text)))
}
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn shown(root: &Path, f: &Path) -> String {
    sys::slashed(f.strip_prefix(root).unwrap_or(f))
}

/// The contracts of a project, without anything that doesn't matter to what they promise.
pub fn describe(p: &Project, root: &Path) -> Map<String, Json> {
    let functions = p.raw["functions"].as_array().map(Vec::as_slice).unwrap_or_default();
    // `source` is there if not all of the rule can be read: the whole text of it and of what it calls. `text` is only the part to show.
    let text = |r: &Json| r.get("source").unwrap_or(&r["text"]).as_str().map(|t| t.replace("\r\n", "\n"));
    let rule = |r: &Json, c: &Json, checked: &[&Json]| {
        let mut out = json!({"name": r["name"], "text": text(r), "logic": if r.get("source").is_some() { Json::Null } else { logic(functions, r["function"].as_str().unwrap_or(""), c, checked) }});
        // Values from the code are in the logic as they are now.
        if let Some(own) = r["own"].as_str() {
            out["uses"] = json!({"from the code": r["uses"], "in": hash(own.as_bytes())});
        }
        out
    };
    let mut out = Map::new();
    for c in p.raw["contracts"].as_array().into_iter().flatten() {
        let result = functions.iter().find(|f| f["name"] == c["function"]).map_or(Json::Null, |f| f["result"].clone());
        let checked = checked(functions, c);
        let rules = |j: &Json| Json::Array(j.as_array().into_iter().flatten().map(|r| rule(r, c, &checked)).collect());
        let trusted = c.get("trusted").cloned().unwrap_or_else(|| json!([]));
        let mut about = json!({
                "target": c.get("target").unwrap_or(&c["label"]), "inputs": c["inputs"], "result": result,
                "requires": rules(&c["requires"]), "ensures": rules(&c["ensures"]),
                "may_fail": if c["may_fail"].is_object() { rule(&c["may_fail"], c, &checked) } else { Json::Null },
                "unroll": c["unroll"], "timeout_ms": c["timeout_ms"], "trusted": trusted,
        });
        if let Some(own) = c["own"].as_str() {
            about["uses"] = json!({"from the code": c["uses"], "in": hash(own.as_bytes())});
        }
        // In case a frontend doesn't find everything that such a rule uses. It is mostly in the same file.
        let rules = [&about["requires"], &about["ensures"]].into_iter().flat_map(|k| k.as_array().into_iter().flatten()).chain([&about["may_fail"]]);
        if rules.into_iter().any(|r| r.is_object() && r["logic"].is_null()) {
            // Without comments, if the frontend can say what the file is like then.
            let text = c["proof"].as_str().map_or_else(|| std::fs::read(root.join(c["file"].as_str().unwrap_or(""))).unwrap_or_default(), |t| t.into());
            about["unread"] = json!(hash(&text));
        }
        out.insert(c["id"].as_str().unwrap_or("").to_owned(), about);
    }
    out
}

/// The name of a function without the number that tells apart versions of it for other types: `pay.ts#fee@3:16$2`, `pay.py#fee@3~2`, `pay.go#fee@3.2`.
fn stem(name: &Json) -> &str {
    let name = name.as_str().unwrap_or("");
    let short = name.trim_end_matches(|c: char| c.is_ascii_digit());
    if short.len() < name.len() { short.strip_suffix(['$', '~', '.']).unwrap_or(name) } else { name }
}

/// The function that a contract is about. Some contracts have one of their own around it, which fills in the defaults. If it isn't clear
/// which one that calls, this has none, and then more has to be approved.
fn checked<'a>(functions: &'a [Json], c: &Json) -> Vec<&'a Json> {
    let Some(f) = functions.iter().find(|f| f["name"] == c["function"]) else { return vec![] };
    if !f["name"].as_str().is_some_and(|n| n.ends_with("$call")) {
        return vec![f];
    }
    let mut called = vec![];
    plain(&f["body"], &mut vec![], &mut called);
    let label = c["label"].as_str().unwrap_or("").rsplit('.').next().unwrap_or("");
    let start = format!("{}#{label}@", f["file"].as_str().unwrap_or(""));
    functions.iter().filter(|g| g["name"].as_str().is_some_and(|n| n.starts_with(&start) && called.iter().any(|c| c == n)) && g["file"] == f["file"] && g["line"] == f["line"]).collect()
}

/// Whose a function in the logic of a rule is. Nothing stands for the proof file, and for what comes with the language.
fn whose(f: &Json, c: &Json, checked: &[&Json]) -> Option<&'static str> {
    let file = f["file"].as_str().unwrap_or("");
    if checked.iter().any(|g| stem(&g["name"]) == stem(&f["name"]) && g["file"] == f["file"] && g["line"] == f["line"]) {
        Some("checked")
    } else {
        (f["file"] != c["file"] && !file.is_empty() && file != "(built in to Python)" && f["name"].as_str().is_some_and(|n| n.contains('#'))).then_some("code")
    }
}

/// A rule and every function it calls, with names, lines and messages taken out. `null` if the frontend refused any of it.
fn logic(functions: &[Json], rule: &str, c: &Json, checked: &[&Json]) -> Json {
    let mut names = vec![rule.to_owned()];
    let mut out = Vec::new();
    while out.len() < names.len() {
        let Some(f) = functions.iter().find(|f| f["name"] == names[out.len()].as_str()) else { return Json::Null };
        let mut vars = Vec::new();
        let params: Vec<Json> = f["params"].as_array().into_iter().flatten().map(|p| json!([variable(&p[0], &mut vars), p[1]])).collect();
        let body = plain(&f["body"], &mut vars, &mut names);
        let mut one = json!({"params": params, "result": f["result"], "body": body});
        if let Some(from) = whose(f, c, checked) {
            one["from"] = json!(from);
            // The values that it takes from the code are in the logic as they are now.
            if let Some(text) = f["reads"].as_str().filter(|_| from == "code") {
                one["reads"] = json!(hash(text.as_bytes()));
            }
        }
        out.push(one);
    }
    Json::Array(out)
}

fn variable(name: &Json, vars: &mut Vec<Json>) -> Json {
    let i = vars.iter().position(|v| v == name).unwrap_or_else(|| {
        vars.push(name.clone());
        vars.len() - 1
    });
    json!(format!("v{i}"))
}

fn plain(j: &Json, vars: &mut Vec<Json>, names: &mut Vec<String>) -> Json {
    match j {
        Json::Array(xs) => Json::Array(xs.iter().map(|x| plain(x, vars, names)).collect()),
        Json::Object(o) => {
            let mut out = Map::new();
            for (k, v) in o {
                let new = match (k.as_str(), v) {
                    ("line" | "msg", _) => continue,
                    ("gap", _) => json!(""),
                    ("let" | "let_in" | "var" | "set" | "push" | "set_index" | "set_field", Json::String(_)) => variable(v, vars),
                    ("call", Json::String(f)) => {
                        let i = names.iter().position(|n| n == f).unwrap_or_else(|| {
                            names.push(f.clone());
                            names.len() - 1
                        });
                        json!(format!("f{i}"))
                    }
                    _ => plain(v, vars, names),
                };
                out.insert(k.clone(), new);
            }
            Json::Object(out)
        }
        _ => j.clone(),
    }
}
