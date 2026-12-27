//! What an expression reads and changes. C lets a compiler choose the order in which it works out the two sides of `+`, or the arguments
//! of a call. CBMC takes one of them, so nothing may depend on it.

use crate::look::{bare, callee, kids, kind, name, ty};
use serde_json::Value as Json;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place<'a> {
    /// A variable of the function whose address nobody takes.
    Local(&'a str),
    /// The same for a global one.
    Global(&'a str),
    /// Anything that a pointer can reach.
    Memory,
    /// What a function does that nobody knows.
    Anything,
}
use Place::*;

#[derive(Clone, Default, Debug)]
pub struct Set<'a> {
    reads: BTreeSet<Place<'a>>,
    writes: BTreeSet<Place<'a>>,
    /// Those that are not in a function that is called.
    direct: BTreeSet<Place<'a>>,
    calls: BTreeSet<&'a str>,
    /// Whether it makes memory, which is new each time.
    pub allocates: bool,
}

impl Set<'_> {
    pub fn writes_anything(&self) -> bool {
        !self.writes.is_empty()
    }
    pub fn reads_anything(&self) -> bool {
        !self.reads.is_empty()
    }
}

pub struct Effects<'a> {
    /// Variables that outlive a call, by their number in clang's tree.
    globals: BTreeMap<&'a str, &'a str>,
    /// Variables whose address is taken: the number of a local one, or the name.
    addressed: BTreeSet<&'a str>,
    /// Functions that something other than a call names. A call through a pointer can only be one of these.
    pointed: BTreeSet<&'a str>,
    /// Members that are references or `mutable`, by their number. They can be anything, also in an object that is constant.
    loose: BTreeSet<&'a str>,
    bodies: BTreeMap<&'a str, Vec<&'a Json>>,
    known: RefCell<BTreeMap<&'a str, Set<'a>>>,
}

fn meets(a: &BTreeSet<Place>, b: &BTreeSet<Place>) -> bool {
    a.iter().any(|x| b.iter().any(|y| x == y || (*x == Anything && !matches!(y, Local(_))) || (*y == Anything && !matches!(x, Local(_)))))
}

/// Functions of the C library that change nothing that a program can see.
const PURE: &[&str] = &["malloc", "calloc", "abs", "labs", "llabs", "exit", "_Exit", "abort", "__assert_fail"];
const READS: &[&str] = &["strlen", "strcmp", "strncmp", "memcmp"];

/// What an expression names or is a part of.
enum Root<'a> {
    Variable(&'a Json),
    /// A `static` member of a class, by its number.
    Shared(&'a str),
    /// Something behind a pointer or a reference.
    Far,
}

/// The variables that an expression can be a part of, without going through a pointer. In C++, `(c ? a : b)`, `(a = 1)` and `++a` are variables, too.
fn roots<'a>(e: &'a Json, out: &mut Vec<Root<'a>>) {
    let e = bare(e);
    let first = kids(e).next();
    let inside = match kind(e) {
        "DeclRefExpr" if ["VarDecl", "ParmVarDecl"].contains(&kind(&e["referencedDecl"])) => return out.push(Root::Variable(&e["referencedDecl"])),
        "MemberExpr" if e["isArrow"] != true => {
            out.extend(e["referencedMemberDecl"].as_str().map(Root::Shared));
            first
        }
        "MemberExpr" => {
            out.extend(e["referencedMemberDecl"].as_str().map(Root::Shared));
            None
        }
        "ArraySubscriptExpr" => first.map(bare).filter(|b| b["castKind"] == "ArrayToPointerDecay").and_then(|b| kids(b).next()),
        "BinaryOperator" if e["opcode"] == "," => kids(e).last(),
        "BinaryOperator" if e["opcode"] == "=" => first,
        "CompoundAssignOperator" => first,
        "UnaryOperator" if e["opcode"] == "++" || e["opcode"] == "--" => first,
        "ConditionalOperator" => {
            kids(e).skip(1).for_each(|k| roots(k, out));
            return;
        }
        k if k.ends_with("CastExpr") && e["castKind"] == "NoOp" => first,
        _ => None,
    };
    match inside {
        Some(x) => roots(x, out),
        None => out.push(Root::Far),
    }
}

/// Whether `n` keeps the address of its part `k`, as a reference does. Everything that isn't known to only read or write it does.
pub fn binds(n: &Json, k: &Json) -> bool {
    if !["lvalue", "xvalue"].contains(&k["valueCategory"].as_str().unwrap_or("")) {
        return false;
    }
    let passes_on = n["valueCategory"] == "lvalue" || n["valueCategory"] == "xvalue";
    let first = kids(n).next().is_some_and(|f| std::ptr::eq(f, k));
    match kind(n) {
        "ReturnStmt" => true,
        "ParenExpr" | "ConstantExpr" | "ExprWithCleanups" | "MemberExpr" | "ArraySubscriptExpr" | "ConditionalOperator" | "UnaryExprOrTypeTraitExpr" | "CompoundAssignOperator" => false,
        "BinaryOperator" => !(n["opcode"] == "," || n["opcode"] == "=" && first),
        "UnaryOperator" => false,
        // A copy. Classes with a copy constructor of their own are refused.
        "CXXConstructExpr" if ty(n).trim_start_matches("const ") == ty(k).trim_start_matches("const ") => false,
        c if c.ends_with("CastExpr") => !(passes_on || ["LValueToRValue", "ToVoid", "ArrayToPointerDecay", "FunctionToPointerDecay", "BuiltinFnToFnPtr"].contains(&n["castKind"].as_str().unwrap_or(""))),
        s if s.ends_with("Stmt") => false,
        _ => true,
    }
}

impl<'a> Effects<'a> {
    pub fn new(asts: &[&'a Json], functions: &BTreeMap<&'a str, Vec<(usize, &'a Json)>>) -> Self {
        let bodies = functions.iter().map(|(n, ds)| (*n, ds.iter().filter_map(|d| kids(d.1).any(|k| k["kind"] == "CompoundStmt").then_some(d.1)).collect())).collect();
        let mut e = Effects { globals: BTreeMap::new(), addressed: BTreeSet::new(), pointed: BTreeSet::new(), loose: BTreeSet::new(), bodies, known: RefCell::default() };
        asts.iter().for_each(|a| e.outlive(a, true));
        asts.iter().for_each(|a| e.take(a, false));
        e
    }

    fn outlive(&mut self, n: &'a Json, top: bool) {
        let top = top && !["FunctionDecl", "CXXMethodDecl", "CXXConstructorDecl"].contains(&kind(n));
        if n["kind"] == "VarDecl" && (top || n["storageClass"].is_string()) {
            self.globals.extend(n["id"].as_str().map(|id| (id, name(n))));
        }
        if n["kind"] == "FieldDecl" && (n["mutable"] == true || ty(n).contains('&')) {
            self.loose.extend(n["id"].as_str());
        }
        kids(n).for_each(|k| self.outlive(k, top));
    }

    fn address(&mut self, e: &'a Json) {
        let mut all = Vec::new();
        roots(e, &mut all);
        self.addressed.extend(all.into_iter().filter_map(|r| match r {
            Root::Variable(v) => v["id"].as_str().map(|id| self.globals.get(id).copied().unwrap_or(id)),
            Root::Shared(id) => self.globals.get(id).copied(),
            Root::Far => None,
        }));
    }

    /// Finds the variables whose address is taken. `indexed` if the item of an array is taken from `n` right away.
    fn take(&mut self, n: &'a Json, indexed: bool) {
        match kind(n) {
            "DeclRefExpr" if n["referencedDecl"]["kind"] == "FunctionDecl" => _ = n["referencedDecl"]["name"].as_str().map(|f| self.pointed.insert(f)),
            "UnaryOperator" if n["opcode"] == "&" => kids(n).for_each(|k| self.address(k)),
            "ImplicitCastExpr" if n["castKind"] == "ArrayToPointerDecay" && !indexed => kids(n).for_each(|k| self.address(k)),
            // The object of a method.
            "CXXMemberCallExpr" | "CXXOperatorCallExpr" => kids(n).filter(|k| k["kind"] == "MemberExpr").flat_map(kids).for_each(|k| self.address(k)),
            _ => {}
        }
        for (i, k) in kids(n).enumerate() {
            // Attributes of the C library name the function that frees some memory.
            if kind(k).ends_with("Attr") || i == 0 && n["kind"] == "CallExpr" && callee(n).is_some() {
                continue;
            }
            if binds(n, k) {
                self.address(k);
            }
            self.take(k, n["kind"] == "ArraySubscriptExpr" && i == 0 || indexed && n["kind"] == "ParenExpr");
        }
    }

    /// Whether a pointer or a reference can lead to this parameter.
    pub fn addressed(&self, d: &Json) -> bool {
        d["id"].as_str().is_some_and(|id| self.addressed.contains(id))
    }

    fn places(&self, e: &'a Json) -> Vec<Place<'a>> {
        let mut all = Vec::new();
        roots(e, &mut all);
        let global = |name: &'a str| if self.addressed.contains(name) { Memory } else { Global(name) };
        let far = !["StringLiteral", "CompoundLiteralExpr", "PredefinedExpr"].contains(&kind(bare(e)));
        all.into_iter()
            .filter_map(|r| match r {
                Root::Variable(v) if ty(v).contains('&') => Some(Memory),
                Root::Shared(id) if self.loose.contains(id) => Some(Memory),
                // Nothing can change it.
                Root::Variable(v) if ty(v).starts_with("const ") && !ty(v).contains('*') && self.loose.is_empty() => None,
                Root::Variable(v) => v["id"].as_str().map(|id| match self.globals.get(id) {
                    Some(name) => global(name),
                    None if self.addressed.contains(id) => Memory,
                    None => Local(id),
                }),
                Root::Shared(id) => self.globals.get(id).map(|name| global(name)),
                Root::Far => far.then_some(Memory),
            })
            .collect()
    }

    fn collect(&self, n: &'a Json, s: &mut Set<'a>) {
        let first = kids(n).next();
        match kind(n) {
            "UnaryExprOrTypeTraitExpr" => return,
            "ImplicitCastExpr" if n["castKind"] == "LValueToRValue" => s.reads.extend(first.into_iter().flat_map(|e| self.places(e))),
            "BinaryOperator" if n["opcode"] == "=" => self.change(first, s),
            "CompoundAssignOperator" => {
                self.change(first, s);
                s.reads.extend(first.into_iter().flat_map(|e| self.places(e)));
            }
            "UnaryOperator" if n["opcode"] == "++" || n["opcode"] == "--" => {
                self.change(first, s);
                s.reads.extend(first.into_iter().flat_map(|e| self.places(e)));
            }
            "CallExpr" | "CXXMemberCallExpr" | "CXXOperatorCallExpr" => {
                s.reads.extend(kids(n).skip(1).filter(|k| k["valueCategory"] == "lvalue").flat_map(|k| self.places(k)));
                s.allocates |= matches!(callee(n), Some("malloc" | "calloc" | "realloc"));
                match callee(n) {
                    Some(f) if self.bodies.get(f).is_some_and(|b| !b.is_empty()) => _ = s.calls.insert(f),
                    Some(f) if PURE.contains(&f) || f.starts_with("__builtin_") && !f.ends_with("_overflow") => {}
                    Some(f) if READS.contains(&f) => _ = s.reads.insert(Memory),
                    Some("fabs" | "fabsf" | "floor" | "floorf" | "ceil" | "ceilf" | "trunc" | "truncf" | "round" | "roundf" | "rint" | "rintf" | "nearbyint" | "nearbyintf" | "fmin" | "fmax" | "fminf" | "fmaxf") => {}
                    Some("free" | "realloc" | "memcpy" | "memmove" | "memset" | "strcpy" | "strncpy" | "strcat" | "__builtin_add_overflow" | "__builtin_sub_overflow" | "__builtin_mul_overflow") => {
                        s.reads.insert(Memory);
                        s.writes.insert(Memory);
                    }
                    None if self.pointed.iter().all(|f| self.bodies.get(f).is_some_and(|b| !b.is_empty())) => s.calls.extend(&self.pointed),
                    _ => {
                        s.reads.insert(Anything);
                        s.writes.insert(Anything);
                    }
                }
            }
            "CXXConstructExpr" | "CXXTemporaryObjectExpr" => {
                s.reads.extend(kids(n).filter(|k| k["valueCategory"] == "lvalue").flat_map(|k| self.places(k)));
                let class = ty(n).trim_start_matches("const ").rsplit("::").next().unwrap_or("");
                if let Some((f, _)) = self.bodies.get_key_value(class) {
                    s.calls.insert(f);
                }
            }
            _ => {}
        }
        kids(n).for_each(|k| self.collect(k, s));
    }

    fn change(&self, to: Option<&'a Json>, s: &mut Set<'a>) {
        let p: Vec<_> = to.into_iter().flat_map(|e| self.places(e)).collect();
        s.writes.extend(p.iter().cloned());
        s.direct.extend(p);
    }

    /// What this code and everything that it calls does.
    pub fn in_code(&self, n: &'a Json) -> Set<'a> {
        let mut s = Set::default();
        self.collect(n, &mut s);
        for f in s.calls.clone() {
            let of = self.of(f);
            s.allocates |= of.allocates;
            s.reads.extend(of.reads);
            s.writes.extend(of.writes);
        }
        s
    }

    /// What a function does that others can see.
    pub fn of(&self, f: &'a str) -> Set<'a> {
        if let Some(s) = self.known.borrow().get(f) {
            return s.clone();
        }
        let mut all = Set::default();
        let (mut todo, mut seen) = (vec![f], BTreeSet::new());
        while let Some(f) = todo.pop() {
            if seen.insert(f) {
                let mut s = Set::default();
                self.bodies.get(f).into_iter().flatten().for_each(|b| self.collect(b, &mut s));
                todo.extend(&s.calls);
                all.allocates |= s.allocates;
                all.reads.extend(s.reads.into_iter().filter(|p| !matches!(p, Local(_))));
                all.writes.extend(s.writes.into_iter().filter(|p| !matches!(p, Local(_))));
            }
        }
        self.known.borrow_mut().insert(f, all.clone());
        all
    }

    /// Whether a value is worked out from what it is stored to.
    pub fn overlap(&self, to: &'a Json, value: &'a Json) -> bool {
        meets(&self.places(to).into_iter().collect(), &self.in_code(value).reads)
    }

    /// Why the result of this expression depends on which part of it is worked out first.
    pub fn unordered(&self, n: &'a Json) -> Option<String> {
        let op = n["opcode"].as_str().unwrap_or("");
        let assigns = op == "=" || n["kind"] == "CompoundAssignOperator";
        match kind(n) {
            "BinaryOperator" if ["&&", "||", ","].contains(&op) => return None,
            "BinaryOperator" | "CompoundAssignOperator" | "ArraySubscriptExpr" | "CallExpr" | "CXXMemberCallExpr" | "CXXOperatorCallExpr" | "InitListExpr" | "CXXConstructExpr" | "CXXTemporaryObjectExpr" => {}
            _ => return None,
        }
        let parts: Vec<Set> = kids(n).map(|k| self.in_code(k)).collect();
        if parts.iter().all(|p| p.writes.is_empty()) {
            return None;
        }
        let clash = |a: &Set, b: &Set| meets(&a.writes, &b.reads) || meets(&a.writes, &b.writes) || meets(&b.writes, &a.reads);
        let mut bad = parts.iter().enumerate().any(|(i, a)| parts[i + 1..].iter().any(|b| clash(a, b)));
        if let (true, [_, value]) = (assigns, &parts[..]) {
            let to: BTreeSet<Place> = kids(n).next().into_iter().flat_map(|e| self.places(e)).collect();
            // The new value is there before it is stored, but `i = i++` stores twice.
            bad |= meets(&value.direct, &to) || op != "=" && meets(&value.writes, &to);
        }
        let what = match kind(n) {
            "CallExpr" | "CXXMemberCallExpr" | "CXXConstructExpr" | "CXXTemporaryObjectExpr" => "one argument of this call changes something that another one uses".to_owned(),
            "InitListExpr" => "one value in these braces changes something that another one uses".to_owned(),
            _ if assigns => format!("one side of this `{op}` changes something that the other one uses"),
            "ArraySubscriptExpr" => "this index changes something that the array uses".to_owned(),
            _ => format!("one side of this `{op}` changes something that the other one uses"),
        };
        bad.then(|| format!("{what}, and compilers may choose which comes first. Put one of them in a variable before that"))
    }
}
