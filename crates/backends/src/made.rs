//! What a contract was made of: its own code after the preprocessor, and everything that this names, directly or through other code, apart
//! from the function that it checks. The gate makes this for the approved files and for the new ones, on the same computer, and compares.
//!
//! This is clang's tree of the code, so macros, `#include` and `#if` have done their work, and it is clear which function a call means.

use crate::look::{self, bare, core, kids, kind, name, span, start, ty};
use crate::text::{Line, marker, tokens, user_lines};
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// One thing that a contract uses, or a statement of it.
#[derive(Clone, Default, PartialEq)]
pub struct Part {
    /// All that it means. Only good to compare.
    pub means: BTreeSet<String>,
    /// How it is written, after the preprocessor.
    pub shown: String,
}

#[derive(Default)]
pub struct Made {
    /// By the name of the contract, and what each part is, such as `promise "small"` or `MOST`.
    pub contracts: BTreeMap<String, BTreeMap<String, Part>>,
    /// The files of the user that were read.
    pub files: BTreeSet<String>,
}

/// A declaration outside of functions, or in a class, and the class or enum that it is in.
#[derive(Clone, Copy)]
struct Found<'a> {
    unit: usize,
    d: &'a Json,
    owner: Option<&'a Json>,
}

struct Trees<'a> {
    key: &'a str,
    root: String,
    units: &'a [look::Unit],
    lines: Vec<Vec<Line<'a>>>,
    ids: Vec<HashMap<&'a str, Found<'a>>>,
    names: BTreeMap<&'a str, Vec<Found<'a>>>,
    /// For each variable that can change, the functions that may write to it.
    writers: BTreeMap<&'a str, Vec<Found<'a>>>,
    /// For each function and variable outside of functions, what names it: functions, and variables that start with it.
    users: BTreeMap<&'a str, Vec<Found<'a>>>,
    /// The namespaces around a declaration, by where that is in memory.
    spaces: HashMap<usize, String>,
}

const TYPES: &[&str] = &["TypedefDecl", "TypeAliasDecl", "RecordDecl", "CXXRecordDecl", "EnumDecl", "ClassTemplateDecl", "TypeAliasTemplateDecl", "ClassTemplateSpecializationDecl", "ClassTemplatePartialSpecializationDecl"];
const FUNCTIONS: &[&str] = &["FunctionDecl", "CXXMethodDecl", "CXXConstructorDecl", "CXXDestructorDecl", "CXXConversionDecl"];
/// Fields of clang's tree that say where something is, or whether other code uses it.
const BESIDE: &[&str] = &["loc", "range", "inner", "array_filler", "isUsed", "isReferenced", "previousDecl", "parentDeclContextId", "mangledName", "typeAliasDeclId", "lookups", "definitionData", "hadMultipleCandidates", "TemplateInstantiationPattern"];

pub fn made(units: &[look::Unit], key: &str, root: &std::path::Path) -> Made {
    let mut t = Trees { key, root: format!("{}/", root.display()), units, lines: vec![], ids: vec![], names: BTreeMap::new(), writers: BTreeMap::new(), users: BTreeMap::new(), spaces: HashMap::new() };
    for (i, u) in units.iter().enumerate() {
        t.lines.push(user_lines(u.text(), u.own()));
        t.ids.push(HashMap::new());
        t.collect(i, u.tree(), None, "");
    }
    let bodies: Vec<Found> = t.ids.iter().flat_map(HashMap::values).copied().filter(|f| FUNCTIONS.contains(&kind(f.d)) || kind(f.d) == "VarDecl").collect();
    for f in bodies {
        t.writes(f.unit, f.d, f, &mut vec![]);
    }
    let start = format!("{key}contract_");
    // Also those of which only macros are left.
    let files = |u: &look::Unit| -> Vec<String> { u.text().lines().filter_map(marker).filter(|m| !m.system && !m.file.starts_with('<') && !std::path::Path::new(&m.file).starts_with(u.own())).map(|m| m.file).collect() };
    let mut out = Made { files: units.iter().flat_map(files).collect(), ..Made::default() };
    for f in t.names.range(start.as_str()..).take_while(|(n, _)| n.starts_with(&start)).flat_map(|(_, all)| all).filter(|f| has_body(f.d)) {
        out.contracts.insert(name(f.d)[start.len()..].to_owned(), Walk::new(&t, &name(f.d)[start.len()..]).contract(*f));
    }
    out
}

fn has_body(d: &Json) -> bool {
    kids(d).any(|k| k["kind"] == "CompoundStmt" || k["kind"] == "CXXTryStmt")
}

/// `const int x`, but not `const int *x`.
fn fixed(t: &str) -> bool {
    t.ends_with("const") || t.starts_with("const ") && !t.contains(['*', '&'])
}

impl<'a> Trees<'a> {
    fn collect(&mut self, unit: usize, n: &'a Json, owner: Option<&'a Json>, space: &str) {
        for d in kids(n) {
            let k = kind(d);
            if !k.ends_with("Decl") {
                continue;
            }
            let f = Found { unit, d, owner };
            if let Some(id) = d["id"].as_str() {
                // A template lists its versions once more, with nothing in them.
                let old = self.ids[unit].entry(id).or_insert(f);
                if kids(old.d).next().is_none() {
                    *old = f;
                }
            }
            if !name(d).is_empty() {
                self.names.entry(name(d)).or_default().push(f);
            }
            if !space.is_empty() {
                self.spaces.insert(std::ptr::from_ref(d) as usize, space.to_owned());
            }
            if k == "NamespaceDecl" {
                self.collect(unit, d, owner, &format!("{space}{}::", name(d)));
            } else if ["LinkageSpecDecl", "ExportDecl"].contains(&k) {
                self.collect(unit, d, owner, space);
            } else if k.ends_with("RecordDecl") || k.ends_with("TemplateDecl") || k.ends_with("SpecializationDecl") || k == "EnumDecl" {
                self.collect(unit, d, Some(d), space);
            }
        }
    }

    /// Whether the user wrote it, and not the system or holdsup.
    fn mine(&self, f: Found) -> bool {
        let (lines, at) = (&self.lines[f.unit], start(f.d));
        lines.partition_point(|l| l.start <= at).checked_sub(1).is_some_and(|i| at < lines[i].start + lines[i].text.len())
    }

    /// The text of a node, in one line, and without what is another one in each run.
    fn text(&self, unit: usize, n: &Json) -> String {
        let (a, b) = span(n);
        let text = self.units[unit].text().get(a..b).unwrap_or("");
        let code: String = text.lines().filter(|l| !l.starts_with("# ")).flat_map(|l| [l, " "]).collect();
        self.clean(&code.split_whitespace().collect::<Vec<_>>().join(" "))
    }
    fn clean(&self, t: &str) -> String {
        t.replace(self.key, "").replace(&self.root, "")
    }

    /// Notes for each variable outside of functions which functions do more with it than read it, and which ones get it from those. Another variable
    /// can have its address. And who uses each of them.
    fn writes(&mut self, unit: usize, n: &'a Json, by: Found<'a>, around: &mut Vec<&'a Json>) {
        let used = n["referencedDecl"]["id"].as_str().or_else(|| n["referencedMemberDecl"].as_str()).and_then(|id| self.ids[unit].get(id));
        if let Some(f) = used.filter(|f| FUNCTIONS.contains(&kind(f.d)) || kind(f.d) == "VarDecl") {
            self.users.entry(name(f.d)).or_default().push(by);
        }
        if n["kind"] == "DeclRefExpr" && n["referencedDecl"]["kind"] == "VarDecl" {
            let var = n["referencedDecl"]["id"].as_str().and_then(|id| self.ids[unit].get(id)).filter(|f| !fixed(ty(f.d)));
            // What happens to `x`, `x.y`, `x[i]` and `(x)`.
            let part = |k: &str| ["ParenExpr", "MemberExpr", "ArraySubscriptExpr"].contains(&k);
            let mut out = around.iter().rev();
            let mut to = out.next();
            while to.is_some_and(|a| part(kind(a)) || a["castKind"] == "ArrayToPointerDecay" || a["castKind"] == "NoOp") {
                to = out.next();
            }
            if let Some(v) = var
                && to.is_none_or(|a| a["castKind"] != "LValueToRValue" && a["kind"] != "UnaryExprOrTypeTraitExpr")
            {
                let given = around.iter().rev().find_map(|a| direct(a)).and_then(|id| self.ids[unit].get(id)).copied();
                self.writers.entry(name(v.d)).or_default().extend([Some(by), given].into_iter().flatten());
            }
        }
        around.push(n);
        for k in kids(n) {
            self.writes(unit, k, by, around);
        }
        around.pop();
    }
}

/// What one contract uses.
struct Walk<'a, 't> {
    t: &'t Trees<'a>,
    label: &'t str,
    out: BTreeMap<String, Part>,
    todo: Vec<Found<'a>>,
    done: BTreeSet<usize>,
    /// The functions that it checks: name and linked name. What they do may change freely.
    checked: BTreeSet<(&'a str, &'a str)>,
    /// Structs, unions and classes. Their fields only count if something uses them, or if something depends on the whole.
    records: Vec<Found<'a>>,
    whole: bool,
    /// The parameters of the function that is being read. What they are called doesn't matter.
    params: Vec<&'a str>,
}

impl<'a, 't> Walk<'a, 't> {
    fn new(t: &'t Trees<'a>, label: &'t str) -> Self {
        Walk { t, label, out: BTreeMap::new(), todo: vec![], done: BTreeSet::new(), checked: BTreeSet::new(), records: vec![], whole: false, params: vec![] }
    }

    fn part(&mut self, what: String, means: String, shown: String) {
        let p = self.out.entry(what).or_default();
        if p.means.insert(means) && !shown.is_empty() && p.shown != shown {
            p.shown = if p.shown.is_empty() { shown } else { format!("{} ... {shown}", p.shown) };
        }
    }

    fn contract(mut self, f: Found<'a>) -> BTreeMap<String, Part> {
        let t = self.t;
        let body: Vec<&'a Json> = kids(f.d).filter(|k| k["kind"] == "CompoundStmt").flat_map(kids).collect();
        let named = |s: &Json, what: &str| look::callee(bare(s)) == Some(&format!("{}{what}", t.key));
        // What comes after the mark of `CALL`.
        let calls: Vec<&'a Json> = body.windows(2).filter(|w| named(w[0], "call")).map(|w| w[1]).collect();
        for c in &calls {
            let mut all = vec![];
            callees(c, &mut all);
            let own: Vec<Found> = all.iter().filter_map(|id| t.ids[f.unit].get(id)).copied().collect();
            let same: Vec<Found> = own.iter().copied().filter(|g| name(g.d) == self.label).collect();
            let first = first_callee(c).and_then(|id| t.ids[f.unit].get(id)).copied();
            self.checked.extend(if same.is_empty() { first.into_iter().collect() } else { same }.iter().map(|g| (name(g.d), g.d["mangledName"].as_str().unwrap_or(""))));
        }
        let mut order = Vec::new();
        for s in &body {
            let means = self.render(f.unit, s);
            order.push(means.clone());
            let args: Vec<&Json> = kids(bare(s)).skip(1).collect();
            // Without the brackets of holdsup's own macro.
            let shown = |n: Option<&&Json>| {
                let text = n.map_or(String::new(), |n| t.text(f.unit, bare(n)));
                let depth = |s: &str| s.matches('(').count() as i32 - s.matches(')').count() as i32;
                let inner = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|t| t.char_indices().all(|(i, c)| c != ')' || depth(&t[..=i]) >= 0));
                inner.unwrap_or(&text).trim().to_owned()
            };
            if named(s, "rule") {
                self.part(format!("promise {}", shown(args.first())), means, shown(args.get(1)));
            } else if named(s, "requires") {
                self.part("callers must ensure".into(), means, shown(args.first()));
            } else if !named(s, "input") && !named(s, "call") {
                self.part("the code of the contract".into(), means, t.text(f.unit, s));
            }
        }
        self.part("the order of its parts".into(), order.join("\n"), String::new());
        loop {
            while let Some(f) = self.todo.pop() {
                if self.done.insert(std::ptr::from_ref(f.d) as usize) {
                    self.declaration(f);
                }
            }
            if !self.whole {
                return self.out;
            }
            let fields: Vec<Found> = self.records.iter().flat_map(|r| kids(r.d).filter(|k| k["kind"] == "FieldDecl").map(|d| Found { unit: r.unit, d, owner: Some(r.d) })).collect();
            for r in std::mem::take(&mut self.records) {
                let all: Vec<&str> = kids(r.d).filter(|k| k["kind"] == "FieldDecl").map(name).collect();
                self.part(title(r), format!("all of {}", all.join(", ")), String::new());
            }
            let before = self.done.len();
            self.todo.extend(fields);
            if self.todo.iter().all(|f| self.done.contains(&(std::ptr::from_ref(f.d) as usize))) && before == self.done.len() {
                self.todo.clear();
                return self.out;
            }
        }
    }

    /// Who uses these functions, also through others, on a way from the function that it checks.
    fn callers(&self, of: BTreeSet<&'a str>) -> Vec<Found<'a>> {
        let mut runs: BTreeSet<&str> = self.checked.iter().map(|c| c.0).collect();
        loop {
            let more: Vec<&str> = self.t.users.iter().filter(|(f, by)| !runs.contains(*f) && by.iter().any(|b| runs.contains(name(b.d)))).map(|(f, _)| *f).collect();
            if more.is_empty() {
                break;
            }
            runs.extend(more);
        }
        let (mut todo, mut seen, mut out) = (of.iter().copied().collect::<Vec<_>>(), of, vec![]);
        while let Some(f) = todo.pop() {
            for b in self.t.users.get(f).into_iter().flatten().filter(|b| runs.contains(name(b.d)) && !self.is_checked(b.d)) {
                out.push(*b);
                if seen.insert(name(b.d)) {
                    todo.push(name(b.d));
                }
            }
        }
        out
    }

    fn is_checked(&self, d: &Json) -> bool {
        FUNCTIONS.contains(&kind(d)) && self.checked.contains(&(name(d), d["mangledName"].as_str().unwrap_or("")))
    }

    fn declaration(&mut self, f: Found<'a>) {
        let (t, k) = (self.t, kind(f.d));
        // Its name is another one in each run, and holdsup itself is the same on both sides.
        if name(f.d).starts_with(t.key) {
            return;
        }
        // Everything with this name that the linker or the compiler takes for the same.
        let linked = f.d["mangledName"].as_str();
        let same: Vec<Found<'a>> = t.names.get(name(f.d)).into_iter().flatten().copied().filter(|g| kind(g.d) == k && g.d["mangledName"].as_str() == linked && (g.unit == f.unit || f.d["storageClass"] != "static" && g.d["storageClass"] != "static")).collect();
        let shown = |d: &Json| t.text(f.unit, d);
        if !t.mine(f) {
            // What the system says about it, which can only be something else if macros came before that.
            // `std::integral_constant<int, 5>::value` is written the same for any number.
            let of: String = f.owner.into_iter().flat_map(kids).filter(|a| a["kind"] == "TemplateArgument").map(|a| self.render(f.unit, a)).collect();
            return self.part(title(f), format!("{k} {} {of}", shown(f.d)), String::new());
        }
        if FUNCTIONS.contains(&k) {
            if self.is_checked(f.d) {
                return;
            }
            let bodies: Vec<Found> = same.iter().copied().filter(|g| has_body(g.d)).collect();
            for g in if bodies.is_empty() { vec![f] } else { bodies } {
                self.params = kids(g.d).filter(|p| p["kind"] == "ParmVarDecl").filter_map(|p| p["id"].as_str()).collect();
                let means = self.render(g.unit, g.d);
                self.params.clear();
                self.part(title(f), means, t.text(g.unit, g.d));
            }
            self.whole |= f.d["explicitlyDefaulted"].is_string();
            if f.d["virtual"] == true || f.owner.is_some() && kids(f.d).any(|a| a["kind"] == "OverrideAttr") {
                // The class of the object decides which one runs.
                self.todo.extend(t.names.get(name(f.d)).into_iter().flatten().filter(|g| kind(g.d) == k));
            }
        } else if k == "VarDecl" {
            let set: Vec<Found> = same.iter().copied().filter(|g| g.d["init"].is_string()).collect();
            for g in if set.is_empty() { vec![f] } else { set } {
                let means = self.render(g.unit, g.d);
                self.part(title(f), means, t.text(g.unit, g.d));
            }
            if let Some(by) = t.writers.get(name(f.d)) {
                let by: Vec<Found> = by.iter().filter(|b| !name(b.d).starts_with(t.key)).copied().collect();
                let names: BTreeSet<&str> = by.iter().map(|b| name(b.d)).collect();
                self.part(title(f), format!("written by {names:?}"), String::new());
                // What they write is what the rule compares with. It can come from who calls them, as in `set(5)`, and so can whether they run.
                self.todo.extend(self.callers(names));
                self.todo.extend(by);
            }
        } else if k == "EnumConstantDecl" {
            let value = f.owner.map_or(String::new(), |e| value(e, f.d, &|n| t.text(f.unit, n)));
            self.part(title(f), value.clone(), value);
        } else if k == "FieldDecl" {
            let means = self.render(f.unit, f.d);
            self.part(title(f), format!("{} {means}", f.owner.map_or("", |o| o["tagUsed"].as_str().unwrap_or(""))), shown(f.d));
        } else if k == "RecordDecl" || k == "CXXRecordDecl" {
            // One without a body only says that there is such a thing.
            let all: Vec<Found> = if name(f.d).is_empty() { vec![f] } else { same.into_iter().filter(|g| g.d["completeDefinition"] == true).collect() };
            for g in all {
                let mut means = format!("{} {}", self.value(g.unit, &g.d["tagUsed"]), self.value(g.unit, &g.d["bases"]));
                for a in kids(g.d) {
                    let special = ["CXXConstructorDecl", "CXXDestructorDecl", "CXXConversionDecl"].contains(&kind(a)) || kind(a) == "CXXMethodDecl" && name(a).starts_with("operator");
                    if kind(a).ends_with("Attr") {
                        means += &self.render(g.unit, a);
                        // clang doesn't say the number of `#pragma pack(1)`.
                        if kind(a) == "MaxFieldAlignmentAttr" {
                            let before = t.units[g.unit].text().get(..start(g.d)).unwrap_or("");
                            means += &before.lines().filter(|l| l.trim_start().starts_with("#pragma pack")).collect::<Vec<_>>().join(";");
                        }
                    } else if special && a["isImplicit"] != true {
                        // A new one can be what the code uses from now on.
                        means += &format!(" {} {}", name(a), ty(a));
                        self.todo.push(Found { unit: g.unit, d: a, owner: Some(g.d) });
                    }
                }
                self.part(title(g), means, String::new());
                self.records.push(g);
            }
        } else if k == "EnumDecl" {
            let means = self.value(f.unit, &f.d["fixedUnderlyingType"]);
            self.part(title(f), means, String::new());
        } else {
            // Types with another name, templates, and whatever else there is.
            let means = self.render(f.unit, f.d);
            self.part(title(f), means, shown(f.d));
        }
    }

    fn follow(&mut self, unit: usize, id: &Json) {
        // Variables and types inside of a function are a part of it.
        if let Some(f) = id.as_str().and_then(|id| self.t.ids[unit].get(id)) {
            self.todo.push(*f);
        }
    }

    fn a_type(&mut self, unit: usize, t: &Json) -> String {
        let (written, plain) = (t["qualType"].as_str().unwrap_or(""), t["desugaredQualType"].as_str());
        for w in [Some(written), plain].into_iter().flatten().flat_map(tokens) {
            let types = self.t.names.get(w.1).into_iter().flatten().filter(|f| f.unit == unit && TYPES.contains(&kind(f.d)));
            self.todo.extend(types);
        }
        // `struct (unnamed struct at fee.h:3:1)`
        let t = plain.unwrap_or(written);
        self.t.clean(&t.split(" at ").enumerate().map(|(i, t)| if i == 0 { t } else { t.split_once(')').map_or("", |t| t.1) }).collect::<Vec<_>>().join(")"))
    }

    fn value(&mut self, unit: usize, v: &'a Json) -> String {
        match v {
            Json::Object(o) if o.contains_key("qualType") => self.a_type(unit, v),
            Json::Object(o) => {
                self.follow(unit, &v["id"]);
                let place = self.place(v);
                let all: Vec<String> = place.iter().cloned().chain(o.iter().filter(|(k, _)| *k != "id" && !(*k == "name" && place.is_some()) && !BESIDE.contains(&k.as_str())).map(|(k, v)| format!("{k}={}", self.value(unit, v)))).collect();
                format!("{{{}}}", all.join(" "))
            }
            Json::Array(xs) => format!("[{}]", xs.iter().map(|x| self.value(unit, x)).collect::<Vec<_>>().join(" ")),
            Json::String(s) if s.starts_with("0x") => {
                self.follow(unit, v);
                String::new()
            }
            Json::String(s) => self.t.clean(s),
            _ => v.to_string(),
        }
    }

    fn place(&self, n: &Json) -> Option<String> {
        self.params.iter().position(|p| n["id"] == **p).map(|i| format!("parameter {i}"))
    }

    /// A node and all that is in it, without where it is. Everything that it names is looked at later.
    fn render(&mut self, unit: usize, n: &'a Json) -> String {
        let k = kind(n);
        if k.ends_with("Comment") {
            return String::new();
        }
        // `(5)` is 5.
        if let (true, Some(inner)) = (k == "ParenExpr", kids(n).next()) {
            return self.render(unit, inner);
        }
        if let Some(d) = direct(n).and_then(|id| self.t.ids[unit].get(id)).filter(|f| self.is_checked(f.d)) {
            // Only what it gives, and what it is given. Its parameters may have other types.
            let kind_of = self.value(unit, &n["type"]);
            let f = kids(n).next().map(core);
            let object: Vec<String> = f.into_iter().filter(|f| f["kind"] == "MemberExpr").flat_map(kids).map(|o| self.render(unit, o)).collect();
            let args: Vec<String> = kids(n).skip(usize::from(k != "CXXConstructExpr" && k != "CXXTemporaryObjectExpr")).map(|a| self.render(unit, unconverted(a))).collect();
            // In C++, there can be another one with the same name.
            let space = self.t.spaces.get(&(std::ptr::from_ref(d.d) as usize)).map_or("", String::as_str);
            let given = if d.d["mangledName"] == d.d["name"] { String::new() } else { self.value(d.unit, &d.d["type"]) };
            return format!("(checked {space}{} {given} gives {kind_of} {} | {})", name(d.d), object.join(" "), args.join(" "));
        }
        let asserts = look::callee(n) == Some("__assert_fail");
        let what = |w: &str| self.t.names.get(w).into_iter().flatten().any(|f| f.d["kind"].as_str().is_some_and(|k| k.contains("RecordDecl") || k.contains("Typedef")));
        // These depend on all fields of a struct, and on their order.
        let types = [ty(n), n["argType"]["qualType"].as_str().unwrap_or("")];
        if (["InitListExpr", "UnaryExprOrTypeTraitExpr", "OffsetOfExpr", "TypeTraitExpr", "DesignatedInitExpr", "CXXParenListInitExpr", "ImplicitValueInitExpr"].contains(&k) || n["castKind"] == "BitCast") && (k == "OffsetOfExpr" || types.iter().flat_map(|t| tokens(t)).chain(kids(n).flat_map(|k| tokens(ty(k)))).any(|w| what(w.1))) {
            self.whole = true;
        }
        let place = self.place(n);
        let mut out = format!("({k} {}", place.as_deref().unwrap_or(""));
        for (key, v) in n.as_object().into_iter().flatten() {
            if key != "id" && key != "kind" && !(key == "name" && place.is_some()) && !BESIDE.contains(&key.as_str()) {
                out += &format!(" {key}={}", self.value(unit, v));
            }
        }
        if let Some(id) = n.get("referencedMemberDecl") {
            self.follow(unit, id);
        }
        for (i, c) in kids(n).enumerate() {
            // The file and the line of an `assert` say nothing about it.
            if !(asserts && (i == 2 || i == 3)) {
                out += &self.render(unit, c);
            }
        }
        out + ")"
    }
}

/// How a person would call it.
fn title(f: Found) -> String {
    let n = if name(f.d).is_empty() { "a type without a name" } else { name(f.d) };
    let of = f.owner.filter(|o| o["kind"] != "EnumDecl").map(name).filter(|o| !o.is_empty() && *o != n);
    format!("`{}{n}`", of.map_or(String::new(), |o| format!("{o}::")))
}

/// The number of a constant of an enum. clang only says it where it is written. If it doesn't, the number counts from that text.
fn value(of: &Json, d: &Json, text: &dyn Fn(&Json) -> String) -> String {
    let (mut from, mut last) = (String::new(), -1i128);
    for c in kids(of).filter(|k| k["kind"] == "EnumConstantDecl") {
        fn written(n: &Json) -> Option<&str> {
            if n["kind"] == "ConstantExpr" { n["value"].as_str() } else { kids(n).find_map(written) }
        }
        let number = |v: &str| match v {
            "true" => Some(1),
            "false" => Some(0),
            _ => v.parse().ok(),
        };
        // An attribute or a comment can stand there, too.
        (from, last) = match kids(c).find(|k| !kind(k).ends_with("Attr") && !kind(k).ends_with("Comment")) {
            Some(k) => written(k).and_then(number).map_or_else(|| (format!("{} + ", text(k)), 0), |n| (String::new(), n)),
            None => (from, last + 1),
        };
        if c["id"] == d["id"] {
            break;
        }
    }
    format!("{from}{last}")
}

fn unconverted(mut n: &Json) -> &Json {
    loop {
        n = bare(n);
        match kids(n).next() {
            Some(k) if n["kind"] == "ImplicitCastExpr" => n = k,
            _ => return n,
        }
    }
}

/// The function that a call names, by clang's number for it.
fn direct(call: &Json) -> Option<&str> {
    if !["CallExpr", "CXXMemberCallExpr", "CXXOperatorCallExpr"].contains(&kind(call)) {
        return None;
    }
    let f = core(kids(call).next()?);
    f["referencedDecl"]["id"].as_str().or_else(|| f["referencedMemberDecl"].as_str())
}

fn callees<'a>(n: &'a Json, out: &mut Vec<&'a str>) {
    out.extend(direct(n));
    kids(n).for_each(|k| callees(k, out));
}

fn first_callee(n: &Json) -> Option<&str> {
    direct(n).or_else(|| kids(n).find_map(first_callee))
}
