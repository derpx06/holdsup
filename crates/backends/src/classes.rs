//! The user's classes, as `javap` shows them, and everything in them that a contract can reach.

use crate::decide::no_code;
use crate::order::{RACE, parameters, problem};
use crate::{allowed, allowed::base};
use std::collections::{BTreeMap, BTreeSet};
use vir::Number;

/// Shows classes as `javap` does.
type Show<'a> = &'a dyn Fn(Vec<String>) -> Result<String, String>;

#[derive(Default)]
pub struct Code {
    /// Everything that isn't part of Java. JBMC gets the same files.
    classes: BTreeMap<String, Class>,
    /// What those extend and implement from Java's library, and what that extends.
    library: BTreeMap<String, Class>,
    /// Methods that `Places.java` has added to them, which only call the one that the class inherits, and which class that is from.
    pub added: BTreeMap<Name, String>,
}

#[derive(Clone, Default)]
pub struct Class {
    file: String,
    supers: Vec<String>,
    pub methods: Vec<Method>,
    /// Name, and words such as `volatile`.
    fields: Vec<(String, Vec<String>)>,
    /// A method that is in the list twice, so that nobody can tell which one a call means.
    twice: Option<String>,
}

#[derive(Clone, Default)]
pub struct Method {
    pub name: String,
    pub descriptor: String,
    /// `static`, `private` and so on.
    words: Vec<String>,
    /// Address, instruction, and what it refers to: a method, a number, or the addresses it can jump to.
    pub code: Vec<(u32, String, String)>,
    /// Where a `try` starts, the first address after it, and its handler.
    pub tries: Vec<(u32, u32, u32)>,
    caught: Vec<String>,
    /// The first address of each line.
    lines: Vec<(u32, u32)>,
    pub numbers: Vec<Number>,
}

impl Class {
    fn method(&self, name: &str, descriptor: &str) -> Option<&Method> {
        self.methods.iter().find(|m| m.name == name && m.descriptor == descriptor)
    }
}

impl Method {
    pub fn is(&self, word: &str) -> bool {
        self.words.iter().any(|w| w == word)
    }
}

/// Class, name and descriptor.
pub type Name = (String, String, String);

#[derive(Default)]
pub struct Facts {
    pub floats: bool,
    pub statics: bool,
    pub numbers: Vec<Number>,
    /// Every method that the contract can reach.
    pub methods: BTreeSet<Name>,
    /// What runs when a class is used for the first time, and nothing more is known about.
    pub starts: BTreeSet<Name>,
    /// The classes of all objects that it can make.
    made: BTreeSet<String>,
    /// Static fields with values that the prover may not know: class and name.
    unsure: BTreeSet<(String, String)>,
    /// Whether these initialisers and constructors are `quiet`. No, while that is being found out.
    quiet: BTreeMap<Name, bool>,
    /// Whether some code tells the exceptions of Java's own instructions apart.
    asks: bool,
    /// Where the prover may raise the wrong one.
    race: Option<Refusal>,
}

/// Why a contract can't be checked, and where that is, if it is known.
pub struct Refusal {
    pub why: String,
    pub place: Option<(String, u32)>,
}

/// A call that depends on the class of the object.
struct Virtual {
    /// The method with the call, and where that is.
    from: String,
    place: (String, u32),
    /// The type that the call names.
    class: String,
    name: String,
    descriptor: String,
}

impl From<String> for Refusal {
    fn from(why: String) -> Self {
        Refusal { why, place: None }
    }
}

/// Whether code in the class `from` may use a method or field of `owner` with these words. The compiler sees to that, but it looks for the
/// method in another order than the JVM.
fn sees(from: &str, owner: &str, words: &[String]) -> bool {
    let is = |w: &str| words.iter().any(|x| x == w);
    let outer = |c: &str| c.split('$').next().unwrap_or("").to_owned();
    is("public") || is("protected") || if is("private") { outer(from) == outer(owner) } else { package(from) == package(owner) }
}

/// Whether text is only joined from numbers and the like, which runs no code of the user and can't fail.
fn joined(descriptor: &str) -> bool {
    descriptor.strip_prefix('(').and_then(|d| d.strip_suffix(")Ljava/lang/String;")).is_some_and(|d| d.chars().all(|c| allowed::primitive(&c.to_string())))
}

fn package(class: &str) -> &str {
    class.rsplit_once('/').map_or("", |p| p.0)
}

fn dots(class: &str) -> String {
    class.replace('/', ".")
}

impl Code {
    pub fn read(names: &[String], added: BTreeMap<Name, String>, show: Show) -> Result<Code, String> {
        let shown = |names: Vec<&String>| -> Result<Vec<(String, Class)>, String> { Ok(read(&show(names.into_iter().map(|n| dots(n)).collect())?)) };
        let mut code = Code { added, ..Code::default() };
        for some in names.chunks(400) {
            code.classes.extend(shown(some.iter().collect())?);
        }
        loop {
            let all = code.classes.values().chain(code.library.values()).flat_map(|c| &c.supers);
            let more: BTreeSet<String> = all.filter(|s| code.any(s).is_none()).cloned().collect();
            if more.is_empty() {
                return Ok(code);
            }
            let mut found: BTreeMap<String, Class> = shown(more.iter().collect())?.into_iter().collect();
            code.library.extend(more.into_iter().map(|n| (n.clone(), found.remove(&n).unwrap_or_default())));
        }
    }

    pub fn has_body(&self, (class, name, descriptor): &Name) -> bool {
        self.class(class).and_then(|c| c.method(name, descriptor)).is_some_and(|m| !m.code.is_empty())
    }

    /// One that isn't part of Java.
    fn class(&self, name: &str) -> Option<&Class> {
        self.classes.get(name)
    }

    fn any(&self, name: &str) -> Option<&Class> {
        self.classes.get(name).or_else(|| self.library.get(name))
    }

    /// A method as the source has it.
    fn method_of(&self, class: &str, name: &str, descriptor: &str) -> Option<&Method> {
        let added = self.added.contains_key(&(class.to_owned(), name.to_owned(), descriptor.to_owned()));
        self.any(class)?.method(name, descriptor).filter(|_| !added)
    }

    /// The same, with those that were added.
    fn all_of(&self, class: &str, name: &str, descriptor: &str) -> Option<&Method> {
        self.any(class)?.method(name, descriptor)
    }

    /// The class and everything above it.
    fn above(&self, class: &str) -> Vec<String> {
        let (mut out, mut todo) = (vec![], vec![class.to_owned()]);
        while let Some(c) = todo.pop() {
            if !out.contains(&c) {
                todo.extend(self.any(&c).map_or(vec![], |c| c.supers.clone()));
                out.push(c);
            }
        }
        out
    }

    /// The class, the one that it extends, and so on.
    fn chain(&self, class: &str) -> Vec<String> {
        std::iter::successors(Some(class.to_owned()), |c| self.any(c)?.supers.first().cloned()).take(1000).collect()
    }

    /// The interfaces above a class that have this method, without those that another one of them extends.
    fn interfaces(&self, class: &str, name: &str, descriptor: &str) -> Vec<String> {
        let chain = self.chain(class);
        let has = |i: &String| !chain.contains(i) && self.method_of(i, name, descriptor).is_some_and(|m| !m.is("private") && !m.is("static"));
        let all: Vec<String> = self.above(class).into_iter().filter(has).collect();
        all.iter().filter(|i| !all.iter().any(|j| j != *i && self.above(j).contains(i))).cloned().collect()
    }

    /// The class with the method that a call names. In the Java Virtual Machine Specification, this is 5.4.3.3 and 5.4.3.4.
    fn owner(&self, class: &str, name: &str, descriptor: &str) -> Option<String> {
        if self.class(class).is_none() {
            return Some(class.to_owned());
        }
        let found = self.chain(class).into_iter().find(|c| self.method_of(c, name, descriptor).is_some());
        found.or_else(|| self.interfaces(class, name, descriptor).into_iter().next())
    }

    /// The classes with the field that a name may mean. Java, the compiler and JBMC look for it in different orders.
    fn holders(&self, class: &str, name: &str) -> BTreeSet<String> {
        let Some(c) = self.class(class) else { return BTreeSet::new() };
        if c.fields.iter().any(|f| f.0 == name) {
            return [class.to_owned()].into();
        }
        c.supers.iter().flat_map(|s| self.holders(s, name)).collect()
    }

    /// The class with the method that runs for an object of the class `object`, as in 5.4.6. None if Java throws an error there, or if
    /// that depends on who can see methods of another package.
    fn selected(&self, object: &str, call: &Virtual) -> Option<String> {
        let (n, d) = (&call.name, &call.descriptor);
        let owner = self.owner(&call.class, n, d)?;
        let named = self.method_of(&owner, n, d)?;
        if named.is("private") {
            return Some(owner);
        }
        for c in self.chain(object) {
            if self.method_of(&c, n, d).is_some_and(|m| !m.is("private") && !m.is("static")) {
                let sees = named.is("public") || named.is("protected") || package(&c) == package(&owner);
                return sees.then_some(c);
            }
        }
        let mut all = self.interfaces(object, n, d);
        all.retain(|i| self.method_of(i, n, d).is_some_and(|m| !m.is("abstract")));
        if all.len() == 1 { all.pop() } else { None }
    }

    /// The classes whose method JBMC may take for a call on the type `class` itself. It looks for one with code, first in the classes that
    /// this one extends, private or not, then in interfaces, in whatever order (`get_inherited_method_implementation`).
    fn roots(&self, class: &str, name: &str, descriptor: &str) -> BTreeSet<String> {
        if let Some(c) = self.chain(class).into_iter().find(|c| self.all_of(c, name, descriptor).is_some_and(|m| !m.is("abstract"))) {
            return [c].into();
        }
        let (mut out, mut without) = (BTreeSet::new(), BTreeSet::new());
        let mut todo = vec![class.to_owned()];
        while let Some(c) = todo.pop() {
            let m = self.all_of(&c, name, descriptor);
            if m.is_some_and(|m| !m.is("abstract")) {
                out.insert(c);
                continue;
            }
            todo.extend(self.any(&c).map_or(vec![], |c| c.supers.clone()));
            if m.is_some() {
                without.insert(c);
            }
        }
        if out.is_empty() { without } else { out }
    }

    /// The classes whose method JBMC may take for an object of the class `object`. For each class below the type that the call names, it
    /// takes the method of that class, or what it took for a class above it, whichever way it got there first
    /// (`get_child_functions_rec` in `remove_virtual_functions.cpp`).
    fn taken(&self, object: &str, call: &Virtual) -> BTreeSet<String> {
        if object == call.class {
            return self.roots(object, &call.name, &call.descriptor);
        }
        if self.all_of(object, &call.name, &call.descriptor).is_some() {
            return [object.to_owned()].into();
        }
        let supers = self.any(object).map_or(vec![], |c| c.supers.clone());
        supers.iter().filter(|s| self.above(s).contains(&call.class)).flat_map(|s| self.taken(s, call)).collect()
    }

    /// Whether JBMC runs the same method as Java for an object of this class, and which one that is.
    fn runs(&self, object: &str, call: &Virtual) -> Result<Name, Refusal> {
        let real = self.selected(object, call);
        let mut taken = self.taken(object, call);
        // It only loads the code of this one.
        taken.extend(self.roots(object, &call.name, &call.descriptor));
        // Then its table has no line for this class, and it takes any other one.
        if object == call.class && self.all_of(object, &call.name, &call.descriptor).is_none() {
            taken.extend(self.classes.keys().filter(|k| self.above(k).contains(&call.class)).flat_map(|k| self.taken(k, call)));
        }
        // It takes a single one, which is the right one, or one that only calls that.
        if let (Some(real), 1, Some(one)) = (&real, taken.len(), taken.first()) {
            let name = (one.clone(), call.name.clone(), call.descriptor.clone());
            if self.class(real).is_some() && self.added.get(&name).unwrap_or(one) == real {
                return Ok(name);
            }
        }
        let why = match real {
            Some(real) if self.class(&real).is_none() => format!("which runs the one of `{}` from the Java library, and the prover has no exact model of it", dots(&real)),
            Some(real) => {
                let other = taken.iter().find(|t| **t != real).map_or("another class".to_owned(), |t| format!("`{}`", dots(t)));
                let advice = if self.method_of(object, &call.name, &call.descriptor).is_some() {
                    "Rename one of them".to_owned()
                } else {
                    format!("Write the method in `{}` too. It can call the one that it inherits", dots(object))
                };
                format!("which runs the method of `{}`, and the prover may take the one of {other}. {advice}", dots(&real))
            }
            None => "and holdsup can't tell which method that runs".to_owned(),
        };
        Err(Refusal { why: format!("{} calls `{}.{}` on a `{}`, {why}", call.from, dots(&call.class), call.name, dots(object)), place: Some(call.place.clone()) })
    }

    /// Whether a call makes an exception with a text that nobody looks at. The prover has no text there.
    fn only_passed_on(&self, call: &str) -> bool {
        let Some((class, "(Ljava/lang/String;)V")) = call.split_once(".\"<init>\":") else { return false };
        let class = class.trim_matches('"');
        if allowed::exception(class) {
            return true;
        }
        let Some(m) = self.class(class).and_then(|c| c.method("<init>", "(Ljava/lang/String;)V")) else { return false };
        let uses: Vec<usize> = (0..m.code.len()).filter(|i| m.code[*i].1 == "aload_1" || m.code[*i].1 == "aload" && m.code[*i].2 == "1").collect();
        matches!(uses[..], [i] if m.code.get(i + 1).is_some_and(|next| self.only_passed_on(&next.2)))
    }

    /// Follows every call from the contract, and refuses what is not on the lists in `allowed.rs`.
    pub fn facts(&self, class: &str, contract: &str, descriptor: &str) -> Result<Facts, Refusal> {
        let mut facts = Facts::default();
        let first: Name = (class.to_owned(), contract.to_owned(), descriptor.to_owned());
        let mut todo = vec![first.clone()];
        let mut used = BTreeSet::new();
        let mut virtuals = Vec::new();
        loop {
            while let Some(at) = todo.pop() {
                if facts.methods.insert(at.clone()) {
                    self.method(&at, &first, &mut facts, &mut todo, &mut used, &mut virtuals)?;
                }
            }
            for made in &facts.made {
                let above = self.above(made);
                for call in virtuals.iter().filter(|c| above.contains(&c.class)) {
                    let name = self.runs(made, call)?;
                    if !facts.methods.contains(&name) {
                        todo.push(name);
                    }
                }
            }
            if todo.is_empty() {
                return match facts.race.take() {
                    Some(r) if facts.asks => Err(r),
                    _ => Ok(facts),
                };
            }
        }
    }

    /// The first use of a class runs its static initialiser and those above it. JBMC does that at other times than the JVM,
    /// so they may only set constants.
    fn uses(&self, class: &str, facts: &mut Facts, used: &mut BTreeSet<String>) -> Result<(), Refusal> {
        if class.starts_with("java/") {
            return Ok(());
        }
        let mut todo = vec![class.to_owned()];
        while let Some(k) = todo.pop() {
            if !used.insert(k.clone()) {
                continue;
            }
            let Some(c) = self.class(&k) else {
                if allowed::parent(&k) {
                    continue;
                }
                return Err(if k.starts_with("java/") { format!("`{}` builds on `{}`, which is not supported yet", dots(class), dots(&k)) } else { no_code(&dots(&k)) }.into());
            };
            todo.extend(c.supers.iter().cloned());
            facts.starts.extend(c.methods.iter().filter(|m| all_values(m)).map(|m| (k.clone(), m.name.clone(), m.descriptor.clone())));
            let at = |m: &Method| Some((c.file.clone(), m.lines.first().map_or(1, |l| l.1)));
            if let Some(name) = &c.twice {
                return Err(format!("holdsup can't tell two methods of `{}` apart that are called `{name}`", dots(&k)).into());
            }
            // Java itself calls these.
            let itself = |m: &&Method| m.name == "finalize" && m.descriptor == "()V" || m.name == "fillInStackTrace" && !m.code.iter().map(|c| c.1.as_str()).eq(["aload_0", "areturn"]);
            if let Some(m) = c.methods.iter().find(itself) {
                return Err(Refusal { why: format!("`{}.{}` is a method that Java calls by itself, and the prover doesn't", dots(&k), m.name), place: at(m) });
            }
            let Some(m) = c.method("<clinit>", "()V") else { continue };
            facts.starts.insert((k.clone(), m.name.clone(), m.descriptor.clone()));
            if !switch_table(m) && !self.quiet(&k, m, facts, used)? {
                let why = format!("the static initialiser of `{}` does more than set its own fields to constants and simple new objects, and the prover may run it too early", dots(&k));
                return Err(Refusal { why, place: at(m) });
            }
        }
        Ok(())
    }

    /// Whether a static initialiser does nothing but set fields of its class to constants, to new arrays of them, or to new objects whose
    /// constructors do no more than that either. Then nobody can tell when it ran.
    fn quiet(&self, class: &str, m: &Method, facts: &mut Facts, used: &mut BTreeSet<String>) -> Result<bool, Refusal> {
        let name = (class.to_owned(), m.name.clone(), m.descriptor.clone());
        if let Some(known) = facts.quiet.get(&name) {
            return Ok(*known);
        }
        facts.quiet.insert(name.clone(), false);
        let is = self.is_quiet(class, m, facts, used)?;
        facts.quiet.insert(name.clone(), is);
        facts.starts.insert(name);
        Ok(is)
    }

    fn is_quiet(&self, class: &str, m: &Method, facts: &mut Facts, used: &mut BTreeSet<String>) -> Result<bool, Refusal> {
        /// The size of an array, or a number if it is small.
        #[derive(Clone, Copy, PartialEq)]
        enum Value {
            This,
            New,
            Array(u32),
            Other(Option<u32>),
            /// Java can't fail while it makes this, but the prover may get it wrong. The number is the size of an array.
            Unsure(u32),
        }
        use Value::{Array, New, Other, This, Unsure};
        let unsure = |v: &Option<Value>| matches!(v, Some(Unsure(_)));
        let starts = m.name == "<clinit>";
        let ops: Vec<&str> = m.code.iter().map(|c| base(&c.1)).collect();
        // javac gives an interface with an `assert` in it this one, and the flag to a class of its own.
        if let Some((helper, _)) = m.code.first().and_then(|c| c.2.split_once(".$assertionsDisabled:")).filter(|_| ops == ["getstatic", "ifeq", "return"]) {
            self.uses(helper.trim_matches('"'), facts, used)?;
            return Ok(true);
        }
        let mut stack = Vec::new();
        let mut code = m.code.as_slice();
        while let Some(((_, op, target), rest)) = code.split_first() {
            code = rest;
            let small = || target.rsplit(' ').next().and_then(|n| n.parse().ok()).or_else(|| op.strip_prefix("iconst_")?.parse().ok());
            // Without a dot: a field of this class, or of one above it. Those can change before this class starts, and show when it did.
            let own = !target.split(':').next().unwrap_or("").contains('.');
            let declared = || own && self.class(class).is_some_and(|c| c.fields.iter().any(|f| Some(f.0.as_str()) == target.split(':').next()));
            let ok = match base(op) {
                // `$assertionsDisabled = !X.class.desiredAssertionStatus()`
                "ldc" if target.starts_with("class ") => {
                    let ops: Vec<&str> = rest.iter().take(6).map(|c| base(&c.1)).collect();
                    code = rest.get(6..).unwrap_or(&[]);
                    ops == ["invokevirtual", "ifne", "iconst", "goto", "iconst", "putstatic"] && rest[5].2.starts_with("$assertionsDisabled:")
                }
                "aload" if op == "aload_0" && !starts => {
                    stack.push(This);
                    true
                }
                "aload" | "iload" | "lload" | "fload" | "dload" => {
                    stack.push(Other(None));
                    !starts
                }
                "aconst_null" | "iconst" | "lconst" | "fconst" | "dconst" | "bipush" | "sipush" | "ldc" | "ldc2" => {
                    stack.push(Other(small()));
                    true
                }
                "newarray" => match stack.pop() {
                    Some(Other(Some(n))) => {
                        stack.push(Array(n));
                        true
                    }
                    _ => false,
                },
                "new" => {
                    let c = target.trim_start_matches("class ").trim_matches('"');
                    self.uses(c, facts, used)?;
                    facts.made.insert(c.to_owned());
                    stack.push(New);
                    true
                }
                "dup" => stack.last().copied().map(|v| stack.push(v)).is_some(),
                "anewarray" | "multianewarray" if starts => {
                    let sizes = if op == "multianewarray" { target.rsplit(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0) } else { 1 };
                    let all: Vec<Option<Value>> = (0..sizes).map(|_| stack.pop()).collect();
                    stack.push(Unsure(if let [Some(Other(Some(n)))] = all[..] { n } else { 0 }));
                    sizes > 0 && all.iter().all(|s| matches!(s, Some(Other(Some(_)))))
                }
                "aastore" => {
                    let (_, i, a) = (stack.pop(), stack.pop(), stack.pop());
                    matches!((i, a), (Some(Other(Some(i))), Some(Unsure(n))) if i < n)
                }
                "iastore" | "lastore" | "fastore" | "dastore" | "bastore" | "castore" | "sastore" => {
                    let (v, i, a) = (stack.pop(), stack.pop(), stack.pop());
                    !unsure(&v) && matches!((i, a), (Some(Other(Some(i))), Some(Array(n))) if i < n)
                }
                "iadd" | "isub" | "imul" | "iand" | "ior" | "ixor" | "ishl" | "ladd" | "lsub" | "lmul" | "land" | "lor" | "lxor" | "lshl" | "dadd" | "dsub" | "dmul" | "ddiv" | "fadd"
                | "fsub" | "fmul" | "fdiv" => {
                    let both = [stack.pop(), stack.pop()];
                    stack.push(Other(None));
                    both.iter().all(|v| matches!(v, Some(Other(_))))
                }
                "ineg" | "lneg" | "dneg" | "fneg" | "i2l" | "i2d" | "i2f" | "i2b" | "i2c" | "i2s" | "l2i" | "l2d" | "l2f" | "d2f" | "f2d" => {
                    let v = stack.pop();
                    stack.push(Other(None));
                    matches!(v, Some(Other(_)))
                }
                // What this initialiser has set before, or zero.
                "getstatic" if starts && declared() => {
                    let name = target.split(':').next().unwrap_or("").to_owned();
                    stack.push(if facts.unsure.contains(&(class.to_owned(), name)) { Unsure(0) } else { Other(None) });
                    true
                }
                "invokedynamic" if starts => {
                    stack.push(Unsure(0));
                    target.starts_with("InvokeDynamic ") && !target.contains(":makeConcat") && target.contains(":()L")
                }
                "invokespecial" => {
                    let (path, d) = target.split_once(':').unwrap_or((target, ""));
                    let (c, name) = path.rsplit_once('.').unwrap_or((class, path));
                    let (c, name) = (c.trim_matches('"').to_owned(), name.trim_matches('"'));
                    let left = stack.len().saturating_sub(parameters(d));
                    let sure = !stack[left..].iter().any(|v| unsure(&Some(*v)));
                    stack.truncate(left);
                    let known = allowed::method(&c, name, d) == Some(true);
                    let there = self.class(&c).and_then(|c| c.method(name, d));
                    let made = stack.pop();
                    sure && name == "<init>" && (made == Some(New) || made == Some(This)) && (known || (c != class || starts || *d != m.descriptor) && there.is_some_and(|m| self.quiet(&c, m, facts, used).unwrap_or(false)))
                }
                "putfield" => {
                    let v = stack.pop();
                    v.is_some() && !unsure(&v) && stack.pop() == Some(This) && own
                }
                "putstatic" => {
                    let v = stack.pop();
                    if unsure(&v) {
                        facts.unsure.insert((class.to_owned(), target.split(':').next().unwrap_or("").to_owned()));
                    }
                    v.is_some() && starts && declared()
                }
                "invokestatic" if target.split_once(':').is_some_and(|(p, d)| p.rsplit_once('.').is_some_and(|(c, n)| starts && c.starts_with("java/") && allowed::method(c, n, d) == Some(true))) => {
                    let left = stack.len().saturating_sub(parameters(target.rsplit(':').next().unwrap_or("")));
                    let sure = stack[left..].iter().all(|v| matches!(v, Other(_)));
                    stack.truncate(left);
                    stack.push(Other(None));
                    sure
                }
                // The array of all constants of an enum.
                "invokestatic" => {
                    stack.push(Other(None));
                    starts && target.starts_with("$values:()") && self.class(class).is_some_and(|c| c.methods.iter().any(|m| m.name == "$values" && all_values(m)))
                }
                "return" => {
                    facts.numbers.extend(m.numbers.iter().cloned());
                    return Ok(rest.is_empty());
                }
                _ => false,
            };
            if !ok {
                return Ok(false);
            }
        }
        Ok(false)
    }

    fn method(
        &self,
        at: &Name,
        first: &Name,
        facts: &mut Facts,
        todo: &mut Vec<Name>,
        used: &mut BTreeSet<String>,
        virtuals: &mut Vec<Virtual>,
    ) -> Result<(), Refusal> {
        let (class, name, descriptor) = at;
        let own = self.class(class).ok_or_else(|| no_code(&dots(class)))?;
        self.uses(class, facts, used)?;
        let Some(m) = own.method(name, descriptor) else { return Ok(()) };
        let here = format!("`{}.{name}`", dots(class));
        let place = |address: u32| (own.file.clone(), m.lines.iter().rev().find(|l| l.0 <= address).or(m.lines.first()).map_or(1, |l| l.1));
        if m.is("synchronized") {
            return Err(Refusal { why: format!("{here} uses `synchronized`, and the prover only follows one thread"), place: Some(place(0)) });
        }
        if m.code.is_empty() {
            return if m.is("abstract") { Ok(()) } else { Err(format!("{here} is native, so there is no Java code to check").into()) };
        }
        if own.supers[0] == "java/lang/Enum" && all_values(m) {
            return Ok(());
        }
        facts.numbers.extend(m.numbers.iter().cloned());
        for c in &m.caught {
            facts.asks |= told_apart(c);
            if !allowed::exception(c) && (c.starts_with("java") || self.class(c).is_none()) {
                return Err(Refusal { why: format!("{here} catches `{}`, which is not supported", dots(&c)), place: Some(place(0)) });
            }
        }
        // Calls that change nothing.
        let mut pure = BTreeSet::new();
        for (i, (address, op, target)) in m.code.iter().enumerate() {
            let refuse = |what: &str| Err(Refusal { why: format!("{here} uses {what}"), place: Some(place(*address)) });
            let after = m.code.get(i + 1).map_or("", |n| n.2.as_str());
            if op == "invokedynamic" && target.split_once(":makeConcatWithConstants:").is_some_and(|(_, d)| joined(d)) && self.only_passed_on(after) {
                continue;
            }
            if let Err(what) = allowed::instruction(op) {
                return refuse(&what);
            }
            let op = base(op);
            facts.floats |= matches!(op, "dadd" | "dsub" | "dmul" | "ddiv" | "fadd" | "fsub" | "fmul" | "fdiv") || op.ends_with("2d") || op.ends_with("2f");
            let next = m.code.get(i + 1).map_or(("", ""), |n| (n.1.as_str(), n.2.as_str()));
            let class_of = |t: &str| t.trim_start_matches("class ").trim_matches('"').to_owned();
            match op {
                "ldc" if target.starts_with("class ") && !next.1.contains("java/lang/Class.desiredAssertionStatus:") => return refuse("a class as a value, which is not supported"),
                "ldc" if target.starts_with("String ") && at != first && !(next.0 == "invokespecial" && next.1.contains("\"<init>\":")) => {
                    return refuse("a text other than as the message of an exception, and texts are not supported yet");
                }
                "ldc" | "ldc2" if !["int ", "float ", "long ", "double ", "class ", "String "].iter().any(|k| target.starts_with(k)) => return refuse("a constant that Java builds while it runs"),
                "new" | "checkcast" | "instanceof" => {
                    let c = class_of(target);
                    facts.asks |= op != "new" && told_apart(&c);
                    if allowed::exception(&c) || c == "java/lang/Object" {
                        continue;
                    }
                    // `clone()` on an array gives an `Object`, but it is another one of the same type.
                    if op == "checkcast" && i > 0 && allowed::array(&c) && m.code[i - 1].2 == format!("\"{c}\".clone:()Ljava/lang/Object;") {
                        continue;
                    }
                    if c.starts_with('[') || c.starts_with("java") {
                        return refuse(&format!("`{}` as a type, which is not supported here", dots(&c)));
                    }
                    self.uses(&c, facts, used)?;
                    if op == "new" {
                        facts.made.insert(c);
                    }
                }
                "getstatic" | "putstatic" | "getfield" | "putfield" => {
                    let Some((path, _)) = target.split_once(':') else { return refuse(&format!("`{op}`, which holdsup can't read")) };
                    let (c, n) = path.rsplit_once('.').unwrap_or((class, path));
                    let c = class_of(c);
                    if c.starts_with("java") || c.starts_with("holdsup/") || c.starts_with("org/cprover/") {
                        return refuse(&format!("`{}.{n}`, which is not supported", dots(&c)));
                    }
                    self.uses(&c, facts, used)?;
                    let holders = self.holders(&c, n);
                    let field = holders.first().and_then(|k| self.class(k)?.fields.iter().find(|f| f.0 == n)).filter(|_| holders.len() == 1);
                    match field {
                        Some((_, words)) if words.iter().any(|w| w == "volatile") => return refuse(&format!("`{n}`, which is volatile, and the prover only follows one thread")),
                        Some((_, words)) if sees(class, holders.first().map_or("", |h| h), words) => {}
                        _ => return refuse(&format!("`{}.{n}`, and holdsup can't tell which field that is. Rename one of them", dots(&c))),
                    }
                    if op == "getstatic" && holders.first().is_some_and(|k| facts.unsure.contains(&(k.clone(), n.to_owned()))) {
                        return refuse(&format!("`{}.{n}`, whose first value the prover can't work out", dots(&c)));
                    }
                    facts.statics |= op.ends_with("static") && n != "$assertionsDisabled";
                }
                "invokestatic" | "invokespecial" | "invokevirtual" | "invokeinterface" => {
                    let Some((path, d)) = target.split_once(':') else { return refuse(&format!("`{op}`, which holdsup can't read")) };
                    let (c, n) = path.rsplit_once('.').unwrap_or((class, path));
                    let (c, n) = (class_of(c), class_of(n));
                    if c == "holdsup/Holdsup" {
                        if at != first {
                            return refuse(&format!("`{n}`, which only works directly inside a contract"));
                        }
                        pure.insert(target.as_str());
                        continue;
                    }
                    if let Some(quiet) = allowed::method(&c, &n, d) {
                        if quiet {
                            pure.insert(target.as_str());
                        }
                        continue;
                    }
                    if c.starts_with("holdsup/") || c.starts_with("org/cprover/") || c.starts_with('[') {
                        return refuse(&format!("`{}.{n}`, which is not supported", dots(&c)));
                    }
                    let Some(owner) = self.owner(&c, &n, d) else { return Err(no_code(&format!("{}.{n}", dots(&c))).into()) };
                    if (&owner, &n) == (&first.0, &first.1) {
                        return refuse("another contract, or itself. Put the shared part in a method of its own");
                    }
                    self.uses(&c, facts, used)?;
                    let Some(callee) = self.class(&owner).and_then(|c| c.method(&n, d)) else {
                        if let Some(quiet) = allowed::method(&owner, &n, d) {
                            if quiet {
                                pure.insert(target.as_str());
                            }
                            continue;
                        }
                        if op == "invokeinterface" && allowed::interface(&owner) {
                            virtuals.push(Virtual { from: here.clone(), place: place(*address), class: c, name: n, descriptor: d.to_owned() });
                            continue;
                        }
                        let full = format!("{}.{n}", dots(&owner));
                        return if owner.starts_with("java") { refuse(&format!("`{full}` from the Java library, and the prover has no exact model of it")) } else { Err(no_code(&full).into()) };
                    };
                    if !sees(class, &owner, &callee.words) {
                        return refuse(&format!("`{}.{n}` from a class that can't see it, so Java throws an error there", dots(&owner)));
                    }
                    if all_values(callee) {
                        pure.insert(target.as_str());
                    }
                    // For these two, JBMC looks only in the class that the call names.
                    if c != owner && matches!(op, "invokespecial" | "invokestatic") {
                        let (above, real) = (c.replace(['/', '$'], "."), owner.replace(['/', '$'], "."));
                        let instead = if op == "invokestatic" { format!("Write `{real}.{n}`") } else { format!("Write the method in `{above}` too") };
                        return refuse(&format!("`{n}` through `{above}`, which only inherits it from `{real}`, and the prover can't find it there. {instead}"));
                    }
                    if op == "invokevirtual" || op == "invokeinterface" {
                        virtuals.push(Virtual { from: here.clone(), place: place(*address), class: c, name: n, descriptor: d.to_owned() });
                    } else {
                        todo.push((owner, n, d.to_owned()));
                    }
                }
                _ => {}
            }
        }
        match problem(m, &|call| pure.contains(call)) {
            Err((address, what)) => Err(Refusal { why: format!("{here} uses {what}"), place: Some(place(address)) }),
            Ok(race) => {
                facts.race = facts.race.take().or(race.map(|a| Refusal { why: format!("{here} has {RACE}"), place: Some(place(a)) }));
                Ok(())
            }
        }
    }
}

/// One of the exceptions that an instruction can raise.
fn told_apart(class: &str) -> bool {
    ["Arithmetic", "NullPointer", "ArrayIndexOutOfBounds", "IndexOutOfBounds", "ClassCast"].iter().any(|n| class.strip_prefix("java/lang/").and_then(|c| c.strip_suffix("Exception")) == Some(*n))
}

/// The two methods of an enum that javac writes, `values` and its helper.
fn all_values(m: &Method) -> bool {
    let ops: Vec<&str> = m.code.iter().map(|c| base(&c.1)).collect();
    match m.name.as_str() {
        "values" => ops == ["getstatic", "invokevirtual", "checkcast", "areturn"] && m.code[0].2.starts_with("$VALUES:") && m.code[1].2.contains(".clone:()"),
        "$values" => m.is("private") && ops.iter().all(|o| ["iconst", "bipush", "sipush", "anewarray", "dup", "getstatic", "aastore", "areturn"].contains(o)),
        _ => false,
    }
}

/// The initialiser of the class that javac writes for a `switch` over an enum. It only fills a table.
fn switch_table(m: &Method) -> bool {
    const OPS: &[&str] = &["invokestatic", "arraylength", "newarray", "putstatic", "getstatic", "invokevirtual", "iconst", "bipush", "sipush", "iastore", "goto", "astore", "return"];
    let call = |t: &str| t.contains(".values:()[L") || t.contains(".ordinal:()I");
    m.caught.iter().all(|c| c == "java/lang/NoSuchFieldError")
        && m.code.iter().any(|c| c.2.contains("$SwitchMap$"))
        && m.code.iter().all(|(_, op, t)| OPS.contains(&base(op)) && (!op.starts_with("invoke") || call(t)) && (op != "putstatic" || t.starts_with("$SwitchMap$")))
}

/// The number in an operand such as `7`, `1, -1`, `int 7654321` or `double 1.5d`.
pub fn number(op: &str, target: &str) -> Option<Number> {
    let whole = |t: &str| t.parse::<i64>().ok().map(|n| Number::Whole(n.into()));
    let (kind, value) = target.split_once(' ').unwrap_or(("", target));
    match base(op) {
        "iconst" | "lconst" => whole(&op.rsplit('_').next()?.replace('m', "-")),
        "dconst" | "fconst" => op.rsplit('_').next()?.parse().ok().map(Number::Float),
        "bipush" | "sipush" => whole(target),
        "iinc" => whole(value),
        "ldc" | "ldc2" => match kind {
            "int" => whole(value),
            "long" => whole(value.trim_end_matches('l')),
            // Without the letter at the end, which is not part of `Infinity`.
            "float" => value.strip_suffix('f')?.parse::<f32>().ok().map(|f| Number::Float(f.into())),
            "double" => value.strip_suffix('d')?.parse().ok().map(Number::Float),
            _ => None,
        },
        _ => None,
    }
}

/// Reads `javap -p -s -c -l`.
pub fn read(shown: &str) -> Vec<(String, Class)> {
    let mut out: Vec<(String, Class)> = Vec::new();
    let (mut header, mut file, mut table) = ("", "", "");
    for l in shown.lines() {
        let t = l.trim();
        if let Some(f) = l.strip_prefix("Compiled from \"") {
            file = f.trim_end_matches('"');
        } else if !l.starts_with(' ') && l.ends_with(" {") {
            // Without type parameters: `class a.B<T extends X> extends a.C<T> implements a.I {`
            let mut depth = 0;
            let bare: String = l.chars().filter(|c| { depth += i32::from(*c == '<'); let keep = depth == 0; depth -= i32::from(*c == '>'); keep }).collect();
            let words: Vec<String> = bare.split([' ', ',']).filter(|w| !w.is_empty()).map(|w| w.replace('.', "/")).collect();
            let Some(k) = words.iter().position(|w| w == "class" || w == "interface") else { continue };
            let name = words.get(k + 1).cloned().unwrap_or_default();
            let folder = package(&name);
            let mut c = Class { file: if folder.is_empty() { file.to_owned() } else { format!("{folder}/{file}") }, ..Class::default() };
            let after = words[k + 1..].iter().skip(1).take_while(|w| *w != "permits" && *w != "{");
            c.supers = after.filter(|w| *w != "extends" && *w != "implements").cloned().collect();
            if name != "java/lang/Object" && (!words.contains(&"extends".to_owned()) || words[k] == "interface") {
                c.supers.insert(0, "java/lang/Object".into());
            }
            out.push((name, c));
        } else if let Some((class, c)) = out.last_mut() {
            let words: Vec<&str> = t.split_whitespace().collect();
            if l.starts_with("  ") && !l.starts_with("   ") {
                header = t;
            } else if let Some(d) = t.strip_prefix("descriptor: ") {
                table = "";
                let before: Vec<String> = header.split('(').next().unwrap_or("").trim_end_matches(';').split(' ').map(str::to_owned).collect();
                let last = before.last().cloned().unwrap_or_default();
                if d.starts_with('(') {
                    // A method can have the name of its class. Only a constructor has no type before its name.
                    let made = last.replace('.', "/") == *class && d.ends_with(")V") && before.iter().rev().nth(1).is_none_or(|t| t != "void");
                    let name: String = if header.starts_with("static {}") { "<clinit>".into() } else if made { "<init>".into() } else { last };
                    if c.method(&name, d).is_some() {
                        c.twice = Some(name.clone());
                    }
                    c.methods.push(Method { name, descriptor: d.into(), words: before, ..Method::default() });
                } else {
                    c.fields.push((last, before));
                }
            } else if t.ends_with(':') && words.len() <= 2 {
                table = t;
            } else if let Some(m) = c.methods.last_mut() {
                match (table, &words[..]) {
                    ("LineNumberTable:", ["line", line, at]) => m.lines.extend(line.trim_end_matches(':').parse().ok().and_then(|l: u32| Some((at.parse().ok()?, l)))),
                    ("Exception table:", [from, to, target, _, ..]) => {
                        if let (Ok(from), Ok(to), Ok(target)) = (from.parse(), to.parse(), target.parse()) {
                            m.tries.push((from, to, target));
                            m.caught.extend(words.get(4).map(|w| (*w).to_owned()));
                        }
                    }
                    ("Code:", _) => {
                        let Some((at, rest)) = t.split_once(": ").filter(|(a, _)| *a == "default" || a.parse::<i64>().is_ok()) else { continue };
                        let (op, rest) = rest.trim().split_once(' ').unwrap_or((rest.trim(), ""));
                        if op.starts_with(|c: char| c.is_ascii_alphabetic()) {
                            let target = match op {
                                "tableswitch" | "lookupswitch" => "",
                                // How many sizes it takes.
                                "multianewarray" => rest.split_once("//").map_or(rest, |r| r.0).rsplit(',').next().unwrap_or("").trim(),
                                _ => rest.split_once("// ").map_or(rest, |r| r.1).trim(),
                            };
                            let target = ["InterfaceMethod ", "Method ", "Field "].iter().find_map(|p| target.strip_prefix(p)).unwrap_or(target);
                            m.numbers.extend(number(op, target));
                            m.code.push((at.parse().unwrap_or(u32::MAX), op.to_owned(), target.to_owned()));
                        } else if let Some((_, _, targets)) = m.code.last_mut() {
                            // `7: 40` is a case of the switch before it.
                            targets.push_str(&format!(" {op}"));
                            m.numbers.extend(at.parse::<i64>().ok().map(|n| Number::Whole(n.into())));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    out
}
