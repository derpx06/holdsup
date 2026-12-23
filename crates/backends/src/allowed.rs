//! The parts of Java's bytecode and library for which JBMC's answers were compared with the JVM's. Everything else is refused.
//!
//! `tests/java/fuzz` writes programs that use all of it. Add something here only together with a program there that uses it.

/// Without the number or `_w` at the end, as `base` returns it.
const INSTRUCTIONS: &[&str] = &[
    "aaload", "aconst_null", "aload", "areturn", "arraylength", "astore", "athrow", "baload", "bastore", "bipush", "caload", "castore", "checkcast", "d2f", "dadd",
    "daload", "dastore", "dcmpg", "dcmpl", "dconst", "ddiv", "dload", "dmul", "dneg", "dreturn", "dstore", "dsub", "dup", "dup2", "dup2_x1", "dup2_x2", "dup_x1",
    "dup_x2", "f2d", "fadd", "faload", "fastore", "fcmpg", "fcmpl", "fconst", "fdiv", "fload", "fmul", "fneg", "freturn", "fstore", "fsub", "getfield",
    "getstatic", "goto", "i2b", "i2c", "i2d", "i2f", "i2l", "i2s", "iadd", "iaload", "iand", "iastore", "iconst", "idiv", "if_acmpeq", "if_acmpne", "if_icmpeq",
    "if_icmpge", "if_icmpgt", "if_icmple", "if_icmplt", "if_icmpne", "ifeq", "ifge", "ifgt", "ifle", "iflt", "ifne", "ifnonnull", "ifnull", "iinc", "iload",
    "imul", "ineg", "instanceof", "invokeinterface", "invokespecial", "invokestatic", "invokevirtual", "ior", "irem", "ireturn", "ishl", "ishr", "istore",
    "isub", "iushr", "ixor", "l2d", "l2f", "l2i", "ladd", "laload", "land", "lastore", "lcmp", "lconst", "ldc", "ldc2", "ldiv", "lload", "lmul", "lneg",
    "lookupswitch", "lor", "lrem", "lreturn", "lshl", "lshr", "lstore", "lsub", "lushr", "lxor", "new", "newarray", "nop", "pop", "pop2", "putfield",
    "putstatic", "return", "saload", "sastore", "sipush", "tableswitch",
];

/// What to say about the instructions that people are most likely to meet.
const REFUSED: &[(&str, &str)] = &[
    ("invokedynamic", "a lambda, a method reference or something else that Java builds while it runs, which the prover can't follow"),
    ("drem", "% on floating point numbers, which the prover gets wrong"),
    ("frem", "% on floating point numbers, which the prover gets wrong"),
    ("monitorenter", "`synchronized`, and the prover only follows one thread"),
    ("monitorexit", "`synchronized`, and the prover only follows one thread"),
    ("anewarray", OBJECTS),
    ("aastore", OBJECTS),
    ("multianewarray", OBJECTS),
];
const OBJECTS: &str = "an array of objects or of arrays, which is not supported yet";

const EXCEPTIONS: &[&str] = &[
    "Throwable", "Exception", "Error", "RuntimeException", "ArithmeticException", "ArrayIndexOutOfBoundsException", "ArrayStoreException", "AssertionError",
    "ClassCastException", "CloneNotSupportedException", "IllegalArgumentException", "IllegalStateException", "IncompatibleClassChangeError", "IndexOutOfBoundsException",
    "NegativeArraySizeException", "NullPointerException", "NumberFormatException", "UnsupportedOperationException",
];

/// Class, names, and the only descriptors for which they were compared. `frontends/java/prover` has `Math`, `Arrays` and `Exact`.
const METHODS: &[(&str, &[&str], &[&str])] = &[
    ("Object", &["<init>"], &["()V"]),
    ("Record", &["<init>"], &["()V"]),
    ("Enum", &["<init>"], &["(Ljava/lang/String;I)V"]),
    ("Enum", &["ordinal"], &["()I"]),
    ("Class", &["desiredAssertionStatus"], &["()Z"]),
    ("Math", &["max", "min"], &["(II)I", "(JJ)J", "(DD)D", "(FF)F"]),
    ("Math", &["abs"], &["(I)I", "(J)J", "(D)D", "(F)F"]),
    ("Math", &["signum"], &["(D)D", "(F)F"]),
    ("Math", &["round"], &["(D)J", "(F)I"]),
    ("Integer", &["max", "min", "sum", "compare"], &["(II)I"]),
    ("Integer", &["signum", "bitCount", "numberOfLeadingZeros", "numberOfTrailingZeros", "highestOneBit", "lowestOneBit"], &["(I)I"]),
    ("Integer", &["toUnsignedLong"], &["(I)J"]),
    ("Long", &["max", "min", "sum"], &["(JJ)J"]),
    ("Long", &["compare"], &["(JJ)I"]),
    ("Long", &["signum", "bitCount", "numberOfLeadingZeros", "numberOfTrailingZeros"], &["(J)I"]),
    ("Long", &["highestOneBit", "lowestOneBit"], &["(J)J"]),
    ("Double", &["isNaN", "isInfinite"], &["(D)Z"]),
];

/// The same for methods that can throw. That happens at once, unlike with JBMC's own instructions.
const THROWING: &[(&str, &[&str], &[&str])] = &[
    ("Math", &["addExact", "subtractExact", "floorDiv", "floorMod"], &["(II)I", "(JJ)J"]),
    ("Math", &["multiplyExact"], &["(II)I"]),
    ("Math", &["negateExact", "incrementExact", "decrementExact"], &["(I)I", "(J)J"]),
    ("Math", &["toIntExact"], &["(J)I"]),
];

/// `iload_1` is an `iload`, and `ldc_w` an `ldc`.
pub fn base(op: &str) -> &str {
    let op = op.trim_end_matches("_w");
    op.rsplit_once('_').filter(|(_, n)| *n == "m1" || n.bytes().all(|b| b.is_ascii_digit())).map_or(op, |b| b.0)
}

/// Says what is wrong with an instruction that is not on the list.
pub fn instruction(op: &str) -> Result<(), String> {
    let op = base(op);
    if INSTRUCTIONS.contains(&op) {
        return Ok(());
    }
    Err(REFUSED.iter().find(|r| r.0 == op).map_or_else(|| format!("the instruction `{op}`, which was never compared with the prover"), |r| r.1.to_owned()))
}

pub fn exception(class: &str) -> bool {
    class.strip_prefix("java/lang/").is_some_and(|c| EXCEPTIONS.contains(&c))
}

/// Whether a class of the user may extend or implement this one from the library.
pub fn parent(class: &str) -> bool {
    matches!(class, "java/lang/Object" | "java/lang/Record" | "java/lang/Enum") || exception(class) || interface(class)
}

/// Interfaces of the library whose methods the user writes. Nothing from the library that is allowed calls them.
pub fn interface(class: &str) -> bool {
    matches!(class, "java/lang/Comparable" | "java/lang/Runnable" | "java/util/Comparator" | "java/io/Serializable") || class.starts_with("java/util/function/")
}

/// Whether the prover has an exact model of a method, and if so, whether it never throws.
pub fn method(class: &str, name: &str, descriptor: &str) -> Option<bool> {
    let known = |all: &[(&str, &[&str], &[&str])]| all.iter().any(|(k, names, ds)| class.strip_prefix("java/lang/") == Some(k) && names.contains(&name) && ds.contains(&descriptor));
    let copy = class == "java/util/Arrays" && name == "copyOf" && descriptor.strip_prefix("([").and_then(|d| d.split_once("I)[")).is_some_and(|(a, b)| a == b && primitive(a));
    let exact = class == "holdsup/Exact" && matches!(name, "toInt" | "toLong");
    // Every array of numbers has this one.
    let clone = array(class) && name == "clone" && descriptor == "()Ljava/lang/Object;";
    if exact || known(METHODS) || exception(class) && name == "<init>" && matches!(descriptor, "()V" | "(Ljava/lang/String;)V") {
        Some(true)
    } else {
        (copy || clone || known(THROWING)).then_some(false)
    }
}

/// An array of numbers, characters or booleans, such as `[I`.
pub fn array(class: &str) -> bool {
    class.strip_prefix('[').is_some_and(primitive)
}

/// The letter of a type that is no object, such as `I`.
pub fn primitive(d: &str) -> bool {
    d.len() == 1 && "BCDFIJSZ".contains(d)
}
