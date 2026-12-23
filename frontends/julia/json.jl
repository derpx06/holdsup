# Just enough JSON for the protocol.

# One value from its tokens. Numbers stay text, so that every range can read them exactly.
function read_json(tokens)
    t = popfirst!(tokens)
    if t == "{"
        out = Dict{String,Any}()
        while tokens[1] != "}"
            tokens[1] == "," && popfirst!(tokens)
            name = read_json(tokens)
            popfirst!(tokens) == ":" || error("bad JSON")
            out[name] = read_json(tokens)
        end
        popfirst!(tokens)
        return out
    elseif t == "["
        out = Any[]
        while tokens[1] != "]"
            tokens[1] == "," && popfirst!(tokens)
            push!(out, read_json(tokens))
        end
        popfirst!(tokens)
        return out
    end
    startswith(t, "\"") && return unescape_string(replace(t[2:prevind(t, end)], "\\/" => "/"))
    return t == "null" ? nothing : t == "true" ? true : t == "false" ? false : String(t)
end

read_json(line::AbstractString) = read_json(SubString{String}[m.match for m in eachmatch(r"\"(?:[^\"\\]|\\.)*\"|[\[\]{},:]|[^\s\[\]{},:\"]+", line)])

function quoted(s)
    s = isvalid(s) ? s : repr(s)
    escaped = replace(s, r"[\x00-\x1f\"\\]" => c -> "\\u" * string(Int(only(c)); base = 16, pad = 4))
    "\"" * escaped * "\""
end

# Any value. What JSON can't hold is written as `string` shows it.
write_json(v::Nothing) = "null"
write_json(v::Bool) = string(v)
write_json(v::Integer) = (s = string(big(v)); abs(big(v)) <= big(2)^53 ? s : quoted(s))
function write_json(v::AbstractFloat)
    x = Float64(v)
    isnan(x) && return "\"NaN\""
    isinf(x) && return x > 0 ? "\"Infinity\"" : "\"-Infinity\""
    return x === -0.0 ? "\"-0\"" : string(x)
end
write_json(v::Union{AbstractString,Symbol,AbstractChar}) = quoted(string(v))
write_json(v::Union{AbstractVector,Tuple,AbstractSet}) = "[" * join(String[write_json(x) for x in v], ",") * "]"
write_json(v::Union{AbstractDict,NamedTuple}) = write_object(String[string(k) for k in keys(v)], Any[x for x in values(v)])
function write_json(v::T) where {T}
    (isstructtype(T) && fieldcount(T) > 0 && !(v isa Union{Function,Type,Module,Number})) || return quoted(string(v))
    write_object(String[string(n) for n in fieldnames(T)], Any[getfield(v, n) for n in fieldnames(T)])
end

write_object(names, values) = "{" * join(String[quoted(n) * ":" * write_json(x) for (n, x) in zip(names, values)], ",") * "}"
