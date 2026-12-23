//! JBMC reads a field, or divides, only where the value is used. In `count + next()` it reads `count` after the call, and in
//! `try { return a / b; }` it divides after the `try`. This follows the values on the stack of a method and refuses it where
//! that could make a difference. It also refuses `>>` and `>>>` by a distance that Java would cut to the size of the type,
//! because JBMC does that only for `<<`.

use crate::classes::Method;
use std::collections::{BTreeMap, BTreeSet};

/// A value on the stack.
#[derive(Clone, Copy, PartialEq)]
struct Value {
    /// long or double
    wide: bool,
    /// Read from an object, an array or a static field.
    heap: bool,
    /// Working it out can throw.
    throws: bool,
    /// `this`, which is never null.
    this: bool,
    /// The largest number that it can be, if that is known and it is not negative.
    max: u32,
}

const PLAIN: Value = Value { wide: false, heap: false, throws: false, this: false, max: u32::MAX };
const WIDE: Value = Value { wide: true, ..PLAIN };

fn either(a: Value, b: Value) -> Value {
    Value { wide: a.wide, heap: a.heap | b.heap, throws: a.throws | b.throws, this: a.this & b.this, max: a.max.max(b.max) }
}

/// The value of a type descriptor such as `J` or `Ljava/lang/String;`, or none for `V`.
fn of_type(d: &str) -> Option<Value> {
    match d {
        "V" => None,
        "J" | "D" => Some(WIDE),
        _ => Some(PLAIN),
    }
}

/// How many parameters a method with this descriptor has.
pub fn parameters(d: &str) -> usize {
    let (mut n, mut rest) = (0, d.trim_start_matches('(').split(')').next().unwrap_or(""));
    while !rest.is_empty() {
        let item = rest.trim_start_matches('[');
        rest = if item.starts_with('L') { item.split_once(';').map_or("", |r| r.1) } else { &item[1..] };
        n += 1;
    }
    n
}

const ORDER: &str = "a value next to a call or an assignment that could change it, such as `count + next()`, and the prover reads it too late. Put it in a variable first";
const LATE: &str = "a `try` whose last step can throw, such as `return a / b`, and the prover loses that exception. Put the value in a variable first";
const SHIFT: &str = "`>>` or `>>>` by a distance that may be negative or larger than the type, which the prover gets wrong. Write `x >> (n & 31)`, or `n & 63` for a long";
const DROPPED: &str = "a value that is thrown away although working it out can fail, as in `switch (a / b) {}`, and the prover forgets that. Put the value in a variable";
const LENGTH: &str = "a `try` in which only the length of an array can fail, and the prover forgets its `catch`. Compare the array with null instead";
const MIXED: &str = "a condition or `switch` with several parts inside of a larger expression, as in `a + (b && c || d ? 1 : 2)`, and the prover mixes up the values around it. Put it in a variable first";
pub const RACE: &str = "two parts that can both fail, as in `xs[i] = a / b`, while some code asks which exception it was. The prover sometimes raises the wrong one. Put the inner value in a variable first";
const UNREADABLE: &str = "an instruction that holdsup doesn't know";

/// What JBMC knows to throw, apart from the length of an array.
const THROWS: &[&str] = &[
    "invoke", "athrow", "getfield", "putfield", "checkcast", "newarray", "idiv", "irem", "ldiv", "lrem", "iaload", "laload", "faload", "daload", "aaload", "baload", "caload", "saload",
    "iastore", "lastore", "fastore", "dastore", "bastore", "castore", "sastore",
];

/// `pure` says whether a call changes nothing. The answer has the address of what is wrong, or of a place where two things
/// can fail and JBMC may raise the exception of the second one.
pub fn problem(m: &Method, pure: &dyn Fn(&str) -> bool) -> Result<Option<u32>, (u32, &'static str)> {
    let mut race = None;
    // JBMC drops a handler if nothing before it can throw, and doesn't know that this can.
    for t in &m.tries {
        let inside = |ops: &[&str]| m.code.iter().find(|c| t.0 <= c.0 && c.0 < t.1 && ops.iter().any(|o| c.1 == *o || c.1.starts_with("invoke") && *o == "invoke"));
        if let (Some(c), None) = (inside(&["arraylength"]), inside(THROWS)) {
            return Err((c.0, LENGTH));
        }
    }
    let at: BTreeMap<u32, usize> = m.code.iter().enumerate().map(|(i, c)| (c.0, i)).collect();
    // Where each instruction goes on, and how many lead to it.
    let mut nexts: Vec<BTreeSet<usize>> = Vec::new();
    let mut before = vec![0; m.code.len()];
    for (i, (address, op, target)) in m.code.iter().enumerate() {
        let jumps = if op.starts_with("if") || op.starts_with("goto") || op.ends_with("switch") { target.as_str() } else { "" };
        let mut next = BTreeSet::new();
        for t in jumps.split_whitespace() {
            next.insert(*t.parse().ok().and_then(|t: u32| at.get(&t)).ok_or((*address, UNREADABLE))?);
        }
        if !(op.starts_with("goto") || op.ends_with("switch") || op.ends_with("return") || op == "athrow") {
            next.insert(i + 1);
        }
        for n in &next {
            *before.get_mut(*n).ok_or((*address, UNREADABLE))? += 1;
        }
        nexts.push(next);
    }
    let mut states: Vec<Option<Vec<Value>>> = vec![None; m.code.len()];
    let mut todo = vec![(0, vec![])];
    todo.extend(m.tries.iter().filter_map(|t| Some((*at.get(&t.2)?, vec![PLAIN]))));
    while let Some((i, new)) = todo.pop() {
        let state = match &states[i] {
            Some(old) if old.len() != new.len() => return Err((m.code[i].0, UNREADABLE)),
            Some(old) => old.iter().zip(&new).map(|(a, b)| either(*a, *b)).collect(),
            None => new,
        };
        if states[i].as_ref() == Some(&state) {
            continue;
        }
        states[i] = Some(state.clone());
        let (address, op, target) = &m.code[i];
        if m.tries.iter().any(|t| t.1 == *address) && state.iter().any(|v| v.throws) {
            return Err((*address, LATE));
        }
        let mut s = state;
        if step(op, target, m.is("static"), &mut s, pure).map_err(|e| (*address, e))? {
            race = Some(*address);
        }
        // JBMC keeps the stack in variables where paths meet. For two such places at once it sets them in the wrong order.
        if !s.is_empty() && nexts[i].iter().filter(|n| before[**n] > 1).count() > 1 {
            return Err((*address, MIXED));
        }
        todo.extend(nexts[i].iter().map(|n| (*n, s.clone())));
    }
    Ok(race)
}

fn step(op: &str, target: &str, is_static: bool, s: &mut Vec<Value>, pure: &dyn Fn(&str) -> bool) -> Result<bool, &'static str> {
    // For JBMC, these are steps of their own, and what is still on the stack is worked out after them.
    let mut race = false;
    let waits = |s: &[Value]| s.iter().any(|v| v.throws);
    // A store, or a call if `calls`, while `s` holds values that were not worked out yet.
    let event = |s: &[Value], calls: bool| if s.iter().any(|v| v.throws || calls && v.heap) { Err(ORDER) } else { Ok(()) };
    fn pop(s: &mut Vec<Value>) -> Result<Value, &'static str> {
        s.pop().ok_or(UNREADABLE)
    }
    let op = op.trim_end_matches("_w");
    let (short, number) = op.split_once('_').unwrap_or((op, ""));
    let kind = |c: Option<char>| if matches!(c, Some('l' | 'd')) { WIDE } else { PLAIN };
    let first = kind(op.chars().next());
    let descriptor = target.rsplit_once(':').map_or("", |t| t.1);
    match short {
        "nop" | "goto" | "return" => {}
        "iconst" | "bipush" | "sipush" => {
            let n = if number.is_empty() { target } else { number };
            s.push(Value { max: n.parse().unwrap_or(u32::MAX), ..PLAIN });
        }
        "aconst" | "fconst" | "ldc" => s.push(PLAIN),
        "lconst" | "dconst" | "ldc2" => s.push(WIDE),
        "aload" => s.push(Value { this: number == "0" && !is_static, ..PLAIN }),
        "iload" | "fload" | "lload" | "dload" => s.push(first),
        "iaload" | "faload" | "aaload" | "baload" | "caload" | "saload" | "laload" | "daload" => {
            pop(s)?;
            pop(s)?;
            s.push(Value { heap: true, throws: true, ..first });
        }
        "istore" | "fstore" | "astore" | "lstore" | "dstore" => {
            pop(s)?;
            event(s, false)?;
        }
        "iinc" => event(s, false)?,
        "iastore" | "fastore" | "bastore" | "castore" | "sastore" | "lastore" | "dastore" => {
            race = pop(s)?.throws;
            pop(s)?;
            pop(s)?;
            event(s, false)?;
        }
        "pop" | "pop2" => {
            let mut v = pop(s)?;
            if short == "pop2" && !v.wide {
                v = either(v, pop(s)?);
            }
            if v.throws {
                return Err(DROPPED);
            }
        }
        // With only one way to go.
        "tableswitch" | "lookupswitch" if target.split_whitespace().collect::<BTreeSet<_>>().len() < 2 => {
            if pop(s)?.throws {
                return Err(DROPPED);
            }
        }
        "athrow" => {
            pop(s)?;
            event(s, false)?;
        }
        "ireturn" | "lreturn" | "freturn" | "dreturn" | "areturn" | "tableswitch" | "lookupswitch" | "ifnull" | "ifnonnull" | "ifeq" | "ifne" | "iflt" | "ifge"
        | "ifgt" | "ifle" => race = pop(s)?.throws && waits(s),
        "if" => {
            let both = either(pop(s)?, pop(s)?);
            race = both.throws && waits(s);
        }
        "swap" => {
            let (b, a) = (pop(s)?, pop(s)?);
            s.extend([b, a]);
        }
        // Copies one or two slots and puts them below zero, one or two others.
        "dup" | "dup2" => {
            let take = |s: &mut Vec<Value>, slots: u32| -> Result<Vec<Value>, &'static str> {
                let (mut out, mut n) = (vec![], 0);
                while n < slots {
                    let v = pop(s)?;
                    n += if v.wide { 2 } else { 1 };
                    out.insert(0, v);
                }
                if n == slots { Ok(out) } else { Err(UNREADABLE) }
            };
            let top = take(s, if short == "dup" { 1 } else { 2 })?;
            let below = take(s, number.trim_start_matches('x').parse().unwrap_or(0))?;
            s.extend(top.iter().chain(&below).chain(&top));
        }
        "ineg" | "lneg" | "fneg" | "dneg" => {
            let v = pop(s)?;
            s.push(Value { max: u32::MAX, ..v });
        }
        "lcmp" | "fcmpl" | "fcmpg" | "dcmpl" | "dcmpg" => {
            let (b, a) = (pop(s)?, pop(s)?);
            s.push(Value { wide: false, max: u32::MAX, ..either(a, b) });
        }
        "arraylength" => {
            let v = pop(s)?;
            s.push(Value { throws: true, heap: v.heap, ..PLAIN });
        }
        "instanceof" => {
            let v = pop(s)?;
            s.push(Value { this: false, max: u32::MAX, ..v });
        }
        "checkcast" => {
            let v = pop(s)?;
            race = waits(s);
            s.push(Value { throws: true, ..v });
        }
        "new" => {
            event(s, false)?;
            s.push(PLAIN);
        }
        "newarray" => {
            pop(s)?;
            event(s, false)?;
            s.push(PLAIN);
        }
        "getstatic" => {
            s.push(Value { heap: true, ..of_type(descriptor).ok_or(UNREADABLE)? });
        }
        "putstatic" => {
            pop(s)?;
            event(s, false)?;
        }
        "getfield" => {
            let v = pop(s)?;
            s.push(Value { heap: true, throws: v.throws || !v.this, ..of_type(descriptor).ok_or(UNREADABLE)? });
        }
        "putfield" => {
            let value = pop(s)?;
            race = !pop(s)?.this && value.throws;
            event(s, false)?;
        }
        "invokestatic" | "invokespecial" | "invokevirtual" | "invokeinterface" | "invokedynamic" => {
            let mut fails = false;
            for _ in 0..parameters(descriptor) + usize::from(!matches!(short, "invokestatic" | "invokedynamic")) {
                fails |= pop(s)?.throws;
            }
            if fails && short == "invokedynamic" {
                return Err(DROPPED);
            }
            race = fails && waits(s);
            if !pure(target) {
                event(s, true)?;
            }
            s.extend(of_type(descriptor.rsplit(')').next().unwrap_or("")));
        }
        _ if op.len() == 3 && op.as_bytes()[1] == b'2' => {
            let v = pop(s)?;
            s.push(Value { wide: kind(op.chars().last()).wide, this: false, max: u32::MAX, ..v });
        }
        _ => {
            let (b, a) = (pop(s)?, pop(s)?);
            let both = Value { wide: first.wide, max: u32::MAX, ..either(a, b) };
            s.push(match &op[1..] {
                "add" | "sub" | "mul" | "or" | "xor" | "shl" => both,
                "and" => Value { max: a.max.min(b.max), ..both },
                "div" | "rem" => Value { throws: both.throws || matches!(op, "idiv" | "irem" | "ldiv" | "lrem"), ..both },
                "shr" | "ushr" if b.max < if first.wide { 64 } else { 32 } => both,
                "shr" | "ushr" => return Err(SHIFT),
                _ => return Err(UNREADABLE),
            });
        }
    }
    Ok(race)
}
