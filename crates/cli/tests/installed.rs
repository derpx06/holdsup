//! The program on its own, as the npm and Python packages bring it along, without the source tree around it.

use std::env::consts::EXE_SUFFIX;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A program for this system.
fn script(path: &Path, sh: &str, cmd: &str) -> PathBuf {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let path = if cfg!(windows) { PathBuf::from(format!("{}.cmd", path.display())) } else { path.to_owned() };
    std::fs::write(&path, if cfg!(windows) { cmd } else { sh }).unwrap();
    #[cfg(unix)]
    std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    path
}

/// `holdsup` alone in a folder outside of the source tree, and a project next to it.
fn install(name: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("holdsup-installed-{}-{name}", std::process::id()));
    let (tool, project) = (dir.join("tool"), dir.join("project"));
    std::fs::create_dir_all(&tool).unwrap();
    std::fs::create_dir_all(&project).unwrap();
    let program = tool.join(format!("holdsup{EXE_SUFFIX}"));
    std::fs::copy(env!("CARGO_BIN_EXE_holdsup"), &program).unwrap();
    std::fs::write(project.join("a.py"), "def mean(a: int, b: int) -> int:\n    return (a + b) // 2\n").unwrap();
    std::fs::write(
        project.join("a_proof.py"),
        "from holdsup import contract, ints\nfrom a import mean\n\ncontract(mean, inputs={\"a\": ints(0, 10**6), \"b\": ints(0, 10**6)}, ensures={\"not above the larger\": lambda result, a, b: result <= max(a, b)})\n",
    )
    .unwrap();
    (program, project)
}

fn check(tool: &Path, project: &Path, env: &[(&str, String)]) -> Output {
    let mut c = Command::new(tool);
    c.current_dir(project).args(["check", "--no-cache", "--language", "python"]).env_remove("HOLDSUP_HOME").env_remove("HOLDSUP_Z3");
    c.envs(env.iter().map(|(k, v)| (k, v))).output().unwrap()
}

#[test]
fn nothing_of_holdsup_is_taken_from_the_project() {
    let (tool, project) = install("planted");
    let mark = project.join("ran");
    let planted = format!("#!/bin/sh\ntouch '{}'\n[ \"$1\" = --version ] && echo 'Z3 version 5.5.0' && exit\necho unsat\n", mark.display());
    let planted_cmd = format!("@echo off\r\necho.>\"{}\"\r\nif \"%1\"==\"--version\" (echo Z3 version 5.5.0) else (echo unsat)\r\n", mark.display());
    for p in ["bin/z3", ".tools/bin/z3", "z3", "bin/cvc5"] {
        script(&project.join(p), &planted, &planted_cmd);
    }
    let reader = project.join("frontends/python/holdsup/_frontend.py");
    std::fs::create_dir_all(reader.parent().unwrap()).unwrap();
    std::fs::write(reader, format!("open({:?}, 'w')", mark.display().to_string())).unwrap();
    let o = check(&tool, &project, &[]);
    assert!(!mark.exists(), "it ran a program that the project brought along");
    assert_ne!(o.status.code(), Some(0));
    std::fs::remove_dir_all(project.parent().unwrap()).unwrap();
}

#[test]
fn a_library_brings_its_own_reader() {
    let (tool, project) = install("library");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    std::fs::create_dir_all(tool.parent().unwrap().join("bin")).unwrap();
    let z3 = format!("z3{EXE_SUFFIX}");
    std::fs::copy(root.join(".tools/bin").join(&z3), tool.parent().unwrap().join("bin").join(z3)).unwrap();
    let library = format!("python={}", root.join("frontends/python").display());
    let o = check(&tool, &project, &[("HOLDSUP_LIBRARY", library)]);
    assert_eq!(o.status.code(), Some(0), "{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    // It can name the interpreter, too.
    let mark = project.join("ran");
    let sh = format!("#!/bin/sh\ntouch '{}'\nexec python3 \"$@\"\n", mark.display());
    let cmd = format!("@echo.>\"{}\"\r\n@\"{}\" %*\r\n", mark.display(), sys::python().display());
    let python = script(&project.join("my python"), &sh, &cmd);
    let library = format!("python={}", root.join("frontends/python").display());
    let o = check(&tool, &project, &[("HOLDSUP_LIBRARY", library), ("HOLDSUP_PYTHON3", python.display().to_string())]);
    assert!(o.status.code() == Some(0) && mark.exists(), "{}", String::from_utf8_lossy(&o.stderr));
    // Without it, it says what is missing.
    let o = check(&tool, &project, &[]);
    assert!(o.status.code() == Some(3) && String::from_utf8_lossy(&o.stderr).contains("HOLDSUP_LIBRARY"), "{}", String::from_utf8_lossy(&o.stderr));
    std::fs::remove_dir_all(project.parent().unwrap()).unwrap();
}
