//! The examples in the skill for AI agents are run as they are written there.

use serde_json::Value as Json;
use std::path::Path;
use std::process::Command;

/// Runs the first code block of `references/PAGE.md` as `proof`, next to the code that it is about.
fn example(page: &str, proof: &str, files: &[(&str, &str)], tested: bool) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(format!("integrations/skills/holdsup/references/{page}.md"))).unwrap();
    let code = text.split("```").nth(1).unwrap().split_once('\n').unwrap().1;
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("skill-{page}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join(proof).parent().unwrap()).unwrap();
    std::fs::write(dir.join(proof), code).unwrap();
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    let o = Command::new(env!("CARGO_BIN_EXE_holdsup")).current_dir(&dir).args(["check", "--json", "--accept", if tested { "TESTED" } else { "BOUNDED" }]).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert_eq!(o.status.code(), Some(0), "{page}: {said}");
    let j: Json = serde_json::from_slice(&o.stdout).unwrap();
    assert!(j["results"].as_array().unwrap().iter().all(|r| r["verdict"] == if tested { "TESTED" } else { "PROVEN" }), "{page}: {said}");
}

fn missing(program: &str) -> bool {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.tools/cbmc/usr/bin");
    let found = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).chain([own]).any(|d| sys::in_folder(&d, program).is_some());
    if !found {
        let language = match program {
            "cargo-kani" => "rust",
            "cbmc" => "c",
            "jbmc" => "java",
            other => other,
        };
        let expected = std::env::var("HOLDSUP_EXPECT").unwrap_or_default();
        assert!(!expected.split_whitespace().any(|l| l == language), "{program} has to be here");
        println!("skipped: {program} is not installed");
    }
    !found
}

#[test]
fn python() {
    let price = "def apply_discount(price: int, off: int) -> int:\n    if price == 0:\n        raise ValueError(\"no price\")\n    return price - off\n\n\ndef total(prices: list[int]) -> int:\n    out = 0\n    for p in prices:\n        out += p\n    return out\n";
    example("python", "price_proof.py", &[("price.py", price)], false);
}

#[test]
fn typescript() {
    let price = "export function applyDiscount(price: number, off: number): number {\n  if (price === 0) throw new Error(\"no price\");\n  return price - off;\n}\n\nexport function total(prices: number[]): number {\n  let out = 0;\n  for (const p of prices) out += p;\n  return out;\n}\n";
    example("typescript", "price.proof.ts", &[("price.ts", price)], false);
}

#[test]
fn go() {
    if missing("go") {
        return;
    }
    let price = "package price\n\nfunc applyDiscount(price, off int) int {\n\tif price == 0 {\n\t\tpanic(\"no price\")\n\t}\n\treturn price - off\n}\n";
    example("go", "price_holdsup_test.go", &[("price.go", price), ("go.mod", "module example.com/price\n\ngo 1.24\n")], false);
}

#[test]
fn ruby() {
    if !missing("ruby") {
        example("ruby", "price_proof.rb", &[("price.rb", "def apply_discount(price, off) = price - off\n")], true);
    }
}

#[test]
fn php() {
    if !missing("php") {
        example("php", "price.proof.php", &[("price.php", "<?php\nfunction applyDiscount(int $price, int $off): int { return $price - $off; }\n")], true);
    }
}

#[test]
fn perl() {
    if !missing("perl") {
        example("perl", "price.proof.pl", &[("Price.pm", "package Price;\nuse strict;\nsub apply_discount { my ($price, $off) = @_; return $price - $off }\n1;\n")], true);
    }
}

#[test]
fn lua() {
    if !missing("lua") {
        example("lua", "price_proof.lua", &[("price.lua", "return { apply_discount = function(price, off) return price - off end }\n")], true);
    }
}

#[test]
fn java() {
    if !missing("jbmc") {
        example("java", "PriceProof.java", &[("Price.java", "class Price {\n  static int applyDiscount(int price, int off) { return price - off; }\n}\n")], false);
    }
}

#[test]
fn c() {
    // CBMC can be on other systems, too, because JBMC comes with it.
    if cfg!(target_os = "linux") && !missing("cbmc") {
        example("c", "price.proof.c", &[("price.c", "static int apply_discount(int price, int off) { return price - off; }\n")], false);
    }
}

#[test]
fn rust() {
    if !missing("cargo-kani") {
        let lib = "pub fn apply_discount(price: i32, off: i32) -> i32 {\n    assert!(price != 0, \"no price\");\n    price - off\n}\n\npub fn total(prices: &[i32]) -> i32 {\n    prices.iter().sum()\n}\n\n#[cfg(feature = \"holdsup\")]\nmod price_proof;\n";
        let cargo = format!("[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nholdsup = {{ path = {:?}, optional = true }}\n\n[workspace]\n", Path::new(env!("CARGO_MANIFEST_DIR")).join("../../frontends/rust"));
        example("rust", "src/price_proof.rs", &[("src/lib.rs", lib), ("Cargo.toml", &cargo)], false);
    }
}
