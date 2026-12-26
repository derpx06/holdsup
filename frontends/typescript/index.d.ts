/** A range of values for one input. Make one with `int`, `number`, `array` and so on. */
export interface Domain<T> {
  readonly __type?: () => T;
}
/** A range with `undefined` in it. A field of an object with such a range can be missing. */
export interface Optional<T> extends Domain<T | undefined> {
  readonly kind: "optional";
}
type Value<D> = D extends Domain<infer T> ? T : never;

/** Whole numbers from `min` to `max`, both included. The function still receives an ordinary `number`. */
export function int(min: number, max: number): Domain<number>;
/** Every `number`, including fractions, NaN and infinities. With bounds: every finite number between them. */
export function number(): Domain<number>;
export function number(min: number, max: number): Domain<number>;
/** Bigints. Leave out a bound to have none on that side. */
export function bigint(min?: bigint, max?: bigint): Domain<bigint>;
export function boolean(): Domain<boolean>;
/** One of these exact strings. */
export function oneOf<const S extends string>(...values: S[]): Domain<S>;
/** Exactly this. For the field that says which kind of object it is, as in `object({ ok: oneOf(true), value: number() })`. */
export function oneOf<const V extends number | boolean>(value: V): Domain<V>;
/**
 * Every string with a length from `min` (0 if left out) to `max`, as `.length` counts it: in UTF-16 units, so a character above U+FFFF, such as "😀", counts as 2, and
 * halves of such characters are included. With `first` and `last`, only the units from the one to the other: `texts({ max: 20, first: " ", last: "~" })`.
 */
export function texts(size: { min?: number; max: number; first?: string; last?: string }): Domain<string>;
/** Arrays with a length from `min` (0 if left out) to `max`. A proof says nothing about longer ones. */
export function array<D extends Domain<any>>(item: D, size: { min?: number; max: number }): Domain<Value<D>[]>;
export function tuple<const D extends readonly Domain<any>[]>(...items: D): Domain<{ -readonly [K in keyof D]: Value<D[K]> }>;
type Fields<F> = Flat<{ [K in keyof F as F[K] extends Optional<any> ? never : K]: Value<F[K]> } & { [K in keyof F as F[K] extends Optional<any> ? K : never]?: Exclude<Value<F[K]>, undefined> }>;
type Flat<T> = { [K in keyof T]: T[K] };
export function object<F extends Record<string, Domain<any>>>(fields: F): Domain<Fields<F>>;
/** One of these objects, which must be possible to tell apart: `union(object({ kind: oneOf("circle"), radius: n }), object({ kind: oneOf("square"), side: n }))`. */
export function union<const D extends readonly Domain<any>[]>(...items: D): Domain<Value<D[number]>>;
/** A value, or `undefined`. */
export function optional<D extends Domain<any>>(item: D): Optional<Value<D>>;
/** A value, or `null`. */
export function nullable<D extends Domain<any>>(item: D): Domain<Value<D> | null>;

export interface Contract<R, I> {
  /** A range for every parameter, by the parameter's name and in the same order. */
  inputs: { [K in keyof I]: Domain<I[K]> };
  /** What callers promise. Inputs that break one of these are not checked. */
  requires?: Record<string, (inputs: I) => boolean>;
  /** What the function promises, each under a name that explains it. */
  ensures: Record<string, (result: R, inputs: I) => boolean>;
  /** The inputs for which the function may throw. Without it, any throw breaks the contract. */
  mayThrow?: (inputs: I) => boolean;
  /** How many times to follow each loop. The default is 16. */
  unroll?: number;
  /** The time limit for each question to the solver, in seconds. The default is 10. */
  timeout?: number;
}

/** States what a function must do. `holdsup check` proves it for every input, or finds one that breaks it. */
export function contract<A extends any[], R, I extends Record<string, any>>(fn: (...args: A) => R, contract: Contract<R, I>): void;
