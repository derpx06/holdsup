"""
What `*_proof.jl` files use: `contract`, and the ranges for its inputs.
"""
module Holdsup

# Compiling this for every shape of inputs would take seconds, and it is not what is being tested.
Base.Experimental.@compiler_options compile=min optimize=0 infer=false

export contract, int, number, bool, one_of, list, tuple_of, record, optional, check_contracts

"""
A range. `vir` is its form in docs/VIR.md, written as JSON. `type` is the type of its values, and `decode` makes one from its JSON,
where numbers are text.
"""
struct Domain
    vir::String
    type::Type
    decode::Function
end

struct Contract
    label::String
    file::String
    line::Int
    f::Any
    inputs::NamedTuple
    ensures::Vector
    requires::Vector
    may_fail::Any
end

"The contracts that were declared, in order."
const declared = Contract[]

"Every value of an integer type. A `BigInt` has no ends."
int(T::Type{<:Integer} = Int) = T === BigInt ? int_range(T, nothing, nothing) : int(typemin(T), typemax(T))

"Integers from `min` to `max`, of the type of the ends."
int(min::T, max::T) where {T<:Integer} = int_range(T, string(min), string(max))
int(min::Integer, max::Integer) = int(promote(min, max)...)
int_range(T, min, max) = Domain("""{"int_range":[$(ending(min)),$(ending(max))]}""", T, j -> parse(T, j))
ending(e) = e === nothing ? "null" : "\"$e\""

"Every Float64, including NaN and infinities."
number() = Domain("""{"f64_any":true}""", Float64, j -> parse(Float64, j))

"Every finite Float64 from `min` to `max`."
function number(min::Real, max::Real)
    bits(x) = "\"0x" * string(reinterpret(UInt64, Float64(x)); base = 16, pad = 16) * "\""
    Domain("""{"f64_range":[$(bits(min)),$(bits(max))]}""", Float64, j -> parse(Float64, j))
end

bool() = Domain("""{"bool_any":true}""", Bool, identity)

"One of these strings or symbols."
function one_of(values::Union{String,Symbol}...)
    names = String[string(v) for v in values]
    any(n -> occursin(r"[\x00-\x1f\"\\]", n), names) && throw(ArgumentError("`one_of` can't take names with quotes or control characters"))
    vir = """{"union_of":[$(join(String["[\"$n\",{\"unit_any\":true}]" for n in names], ","))]}"""
    Domain(vir, Union{map(typeof, values)...}, j -> values[findfirst(==(j), names)])
end

"Vectors with a length from `min` to `max`."
function list(item::Domain; max::Integer, min::Integer = 0)
    Domain("""{"array_of":$(item.vir),"min":$min,"max":$max}""", Vector{item.type}, j -> item.type[item.decode(x) for x in j])
end

fields_vir(names, items) = "{\"record_of\":[" * join(String["[\"$n\",$(d.vir)]" for (n, d) in zip(names, items)], ",") * "]}"

"A tuple with exactly these items. Julia keeps the name `tuple` for itself."
tuple_of(items::Domain...) = Domain(fields_vir(0:length(items)-1, items), Tuple{(d.type for d in items)...}, j -> ((d.decode(x) for (d, x) in zip(items, j))...,))

"A named tuple with these fields."
function record(; fields...)
    names, items = keys(fields), Any[values(fields)...]
    T = NamedTuple{names,Tuple{(d.type for d in items)...}}
    Domain(fields_vir(names, items), T, j -> T(((d.decode(get(j, string(n), nothing)) for (n, d) in zip(names, items))...,)))
end

"A `T`, made with a value for each of its fields, in order: `record(Box, width = int(0, 50), height = int(0, 50))`."
function record(T::Type; fields...)
    names = fieldnames(T)
    Set(keys(fields)) == Set(names) || throw(ArgumentError("`$T` has the fields $(join(names, ", "))"))
    plain = record(; (n => fields[n] for n in names)...)
    Domain(plain.vir, T, j -> T(plain.decode(j)...))
end

"A value or `nothing`."
optional(item::Domain) = Domain("""{"option_of":$(item.vir)}""", Union{Nothing,item.type}, j -> j === nothing ? nothing : item.decode(j))

"""
    contract(f; inputs, ensures = [], requires = [], may_fail = nothing, name = string(f))

States what `f` must do for every input in the ranges.

- `inputs`: a range for every argument, in order, as `(price = int(0, 100), off = int(0, 100))`
- `ensures`: rules as `"name" => result -> ...` or `"name" => (result, i) -> ...`, where `i.price` is an input
- `requires`: rules as `"name" => i -> ...` that callers promise
- `may_fail`: `i -> ...`, whether `f` may throw

A rule holds if it returns `true`.
"""
function contract(f; inputs::NamedTuple, ensures = [], requires = [], may_fail = nothing, name = string(f))
    trace = stacktrace()
    at = trace[findfirst(s -> endswith(string(s.file), "_proof.jl"), trace)]
    label = startswith(name, "#") ? "function" : name
    push!(declared, Contract(label, string(at.file), at.line, f, inputs, ensures, requires, may_fail))
    nothing
end

include("testing.jl")

end
