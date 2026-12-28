//! `holdsup mcp`: lets an AI agent check its work, over the Model Context Protocol on standard input and output.
//!
//! It only offers what can't change what counts as correct. There is deliberately no way to approve a contract, to write
//! the lock or to run the gate with changes allowed.

use serde_json::{Value as Json, json};
use std::io::{BufRead, Write};
use std::process::{Command, Stdio};

const NOTE: &str = "If a rule is BROKEN, fix the function and not the contract. If the contract itself looks wrong, stop and ask a person.";

fn tools() -> Json {
    let path = json!({"type": "string", "description": "A proof file or folder inside the project. Leave out for the whole project."});
    let tool = |name: &str, about: &str, props: Json, required: Json| json!({
        "name": name, "description": format!("{about} {NOTE}"),
        "inputSchema": {"type": "object", "properties": props, "required": required, "additionalProperties": false},
    });
    json!([
        tool("check", "Checks contracts for every allowed input, and returns a failing input for each rule that is broken. Runs the project's code.", json!({"path": path}), json!([])),
        tool("explain", "Explains one result in plain language.", json!({"id": {"type": "string", "description": "The `id` of a result of `check`."}}), json!(["id"])),
        tool("review", "Shows what each contract allows and what the real code then returns for telling inputs. Show this to a person after writing or changing a contract, and ask whether that is what they want: a proven rule can still be the wrong rule. Proves nothing. Runs the project's code.", json!({"path": path}), json!([])),
        tool("strength", "Plants small bugs in the code, in memory only, and shows the ones that no contract would notice. The answer for each contract is STRONG, WEAK, UNDECIDED or SKIPPED.", json!({"path": path}), json!([])),
    ])
}

/// The arguments for our own command line, or what is wrong with the request.
fn arguments(p: &Json) -> Result<Vec<String>, String> {
    let name = p["name"].as_str().unwrap_or("");
    let (key, json) = match name {
        "check" | "strength" | "review" => ("path", true),
        "explain" => ("id", false),
        _ => return Err(format!("there is no tool `{name}`")),
    };
    let args = p["arguments"].as_object().cloned().unwrap_or_default();
    if let Some(k) = args.keys().find(|k| *k != key) {
        return Err(format!("`{name}` takes no `{k}`"));
    }
    let mut out = vec![name.to_owned()];
    if json {
        out.push("--json".into());
    }
    match args.get(key) {
        None if key == "id" => return Err("`explain` needs an `id`".into()),
        None => {}
        Some(Json::String(s)) => {
            let file = s.split('#').next().unwrap_or("");
            let root = std::env::current_dir().and_then(|d| d.canonicalize()).map_err(|e| e.to_string())?;
            let inside = root.join(file).canonicalize().is_ok_and(|f| f.starts_with(&root));
            if s.starts_with('-') || !inside {
                return Err(format!("`{s}` is not in this project"));
            }
            out.push(s.clone());
        }
        Some(_) => return Err(format!("`{key}` has to be text")),
    }
    Ok(out)
}

fn call(p: &Json) -> Json {
    let result = |text: String, bad: bool| json!({"content": [{"type": "text", "text": text}], "isError": bad});
    let args = match arguments(p) {
        Ok(a) => a,
        Err(e) => return result(e, true),
    };
    // In a process of its own, so that nothing it does or prints can end up in the conversation with the agent.
    let me = std::env::current_exe().unwrap_or_else(|_| "holdsup".into());
    match Command::new(me).args(args).stdin(Stdio::null()).output() {
        Ok(o) if o.stdout.is_empty() => result(String::from_utf8_lossy(&o.stderr).trim().to_owned(), true),
        // A broken rule is an answer, and not an error of the tool.
        Ok(o) => result(String::from_utf8_lossy(&o.stdout).into_owned(), false),
        Err(e) => result(format!("can't start holdsup: {e}"), true),
    }
}

pub fn serve() -> std::io::Result<()> {
    let mut out = std::io::stdout();
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let mut send = |j: Json| -> std::io::Result<()> {
            writeln!(out, "{j}")?;
            out.flush()
        };
        let Ok(m) = serde_json::from_str::<Json>(&line) else {
            send(json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "this is not JSON"}}))?;
            continue;
        };
        // A message without an id wants no answer.
        let Some(id) = m.get("id") else { continue };
        let answer = match m["method"].as_str().unwrap_or("") {
            "initialize" => Ok(json!({
                "protocolVersion": m["params"]["protocolVersion"].as_str().filter(|v| ["2024-11-05", "2025-03-26", "2025-06-18"].contains(v)).unwrap_or("2025-06-18"),
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "holdsup", "version": env!("CARGO_PKG_VERSION")},
                "instructions": NOTE,
            })),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": tools()})),
            "tools/call" => Ok(call(&m["params"])),
            other => Err(json!({"code": -32601, "message": format!("unknown method `{other}`")})),
        };
        send(match answer {
            Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
            Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e}),
        })?;
    }
    Ok(())
}
