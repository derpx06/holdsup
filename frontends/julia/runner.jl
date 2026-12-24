# Runs the real functions for holdsup. One JSON object per line each way; see protocol/PROTOCOL.md.
#
# The protocol goes through the files that HOLDSUP_REQUESTS and HOLDSUP_REPLIES name. Standard output is for what the code prints.

module HoldsupRunner

# Compiling this for every shape of inputs would take seconds, and it is not what is being tested.
Base.Experimental.@compiler_options compile=min optimize=0 infer=false

include("json.jl")

const contracts = Pair{String,Any}[]

function load_all(root, files)
    # First, because the project can have Holdsup among its packages, and that would be another one.
    pushfirst!(LOAD_PATH, joinpath(@__DIR__, "src"))
    for (i, f) in enumerate(files)
        # Each file in a module of its own, so that two proofs can use the same names.
        Base.include(Core.eval(Main, Meta.parse("module Proof$i end")), f)
    end
    holdsup = Base.root_module(Base.PkgId("Holdsup"))
    for c in Base.invokelatest(getproperty, holdsup, :declared)
        path = relpath(c.file, root)
        base = "$(Sys.iswindows() ? replace(path, '\\' => '/') : path)#$(c.label)"
        n = 1 + count(x -> x[1] == base || startswith(x[1], base * "."), contracts)
        push!(contracts, (n == 1 ? base : "$base.$n") => c)
    end
end

# The source of a rule, to show to people: what follows the arrow after its name.
function text(c, name)
    code = join(strip.(readlines(c.file)[c.line:end]), " ")
    m = match(Regex("\\Q$name\\E\"?\\s*=>?\\s*(?:\\([^)]*\\)|\\w+)\\s*->\\s*(.*)"), code)
    m === nothing && return name
    depth = 0
    for (at, ch) in pairs(m[1])
        depth += ch in "([{" ? 1 : ch in ")]}" ? -1 : 0
        (depth < 0 || depth == 0 && ch == ',') && return m[1][1:prevind(m[1], at)]
    end
    return m[1]
end

function describe()
    rules(c, rs) = "[" * join(String["{\"name\":$(quoted(n)),\"text\":$(quoted(text(c, n)))}" for (n, _) in rs], ",") * "]"
    all = String[]
    for (id, c) in contracts
        inputs = join(String["[\"$n\",$(d.vir)]" for (n, d) in zip(keys(c.inputs), values(c.inputs))], ",")
        may_fail = c.may_fail === nothing ? "null" : quoted(text(c, "may_fail"))
        push!(all, """{"id":$(quoted(id)),"label":$(quoted(c.label)),"file":$(quoted(first(split(id, '#')))),"line":$(c.line),"inputs":[$inputs],""" *
                   """"requires":$(rules(c, c.requires)),"ensures":$(rules(c, c.ensures)),"may_fail":$may_fail}""")
    end
    return """{"protocol":1,"language":"julia","contracts":[$(join(all, ","))]}"""
end

function call(c, json)
    # Fresh values each time, so that code which changes its inputs can't affect the rules.
    fresh() = NamedTuple{keys(c.inputs)}((Any[d.decode(get(json, string(n), nothing)) for (n, d) in zip(keys(c.inputs), values(c.inputs))]...,))
    holds(rule, result...) =
        try
            (!isempty(result) && applicable(rule, result...) ? rule(result...) : rule(result..., fresh())) === true
        catch
            false
        end
    # First of all, and not where a failure counts as one of the code: an input that can't be made is an error.
    given = fresh()
    all(r -> holds(r[2]), c.requires) || return "{\"allowed\":false}"
    result = try
        c.f(given...)
    catch e
        kind, threw = string(nameof(typeof(e))), sprint(showerror, e)
        startswith(threw, kind) || (threw = "$kind: $threw")
        return write_json((allowed = true, threw = threw, may_fail = c.may_fail !== nothing && holds(c.may_fail)))
    end
    returned = write_json(result)
    rules = join(String[quoted(n) * ":" * string(holds(r, result)) for (n, r) in c.ensures], ",")
    return "{\"allowed\":true,\"returned\":$returned,\"rules\":{$rules}}"
end

function answer(line)
    request = read_json(line)
    op = request["op"]
    op == "describe" && return describe()
    op == "call" && return call(contracts[findfirst(x -> x[1] == request["contract"], contracts)][2], request["inputs"])
    error("unknown request $op")
end

function main(root, files...)
    input, output = open(ENV["HOLDSUP_REQUESTS"]), open(ENV["HOLDSUP_REPLIES"], "w")
    broken = nothing
    try
        load_all(root, files)
    catch e
        broken = sprint(showerror, e)
    end
    for line in eachline(input)
        reply = try
            broken === nothing || error(broken)
            # The functions are newer than this one.
            Base.invokelatest(answer, line)
        catch e
            write_json((error = e isa ErrorException ? e.msg : sprint(showerror, e),))
        end
        println(output, reply)
        flush(output)
    end
end

end

HoldsupRunner.main(ARGS...)
