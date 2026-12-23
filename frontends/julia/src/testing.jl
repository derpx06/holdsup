include("../json.jl")

"One rule of a contract, already checked."
struct Rule
    id::String
    ok::Bool
    message::String
end

"Fails if the rule does not hold, and says why."
verify(rule::Rule) = rule.ok || error(rule.message)

"""
    check_contracts(paths = []; accept = ["TESTED"])

Checks the proof files in these files and folders, or in the whole package. Each rule becomes a test of its own:

    using Holdsup, Test

    @testset verbose = true "contracts" begin # without it, the tests would stop at the first rule that fails
        @testset "\$(rule.id)" for rule in check_contracts(["test"])
            @test Holdsup.verify(rule)
        end
    end

A test that passes is no proof. holdsup can only run Julia code on many inputs, which it calls TESTED. `accept` says which verdicts
besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.

It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Paths start at the package's folder, although
`Pkg.test` runs the tests in `test`. Julia remembers no results.
"""
function check_contracts(paths = String[]; accept = ["TESTED"])
    set = get(ENV, "HOLDSUP_BIN", "")
    bin = isempty(set) ? "holdsup" : set
    arguments = String["check", "--json", "--language", "julia"]
    foreach(a -> push!(arguments, "--accept", a), accept)
    append!(arguments, String[startswith(p, "-") ? "./$p" : p for p in paths])
    here = pwd()
    root = basename(here) == "test" && isfile(joinpath(dirname(here), "Project.toml")) ? dirname(here) : here

    out, err = IOBuffer(), IOBuffer()
    try
        run(pipeline(Cmd(Cmd([bin; arguments]); ignorestatus = true, dir = root); stdin = devnull, stdout = out, stderr = err))
    catch e
        e isa Base.IOError || rethrow()
        error("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n", e.msg)
    end
    report = try
        read_json(String(take!(out)))
    catch
        nothing
    end
    report isa Dict || error("holdsup stopped without a result: ", strip(String(take!(err))))
    report["schema"] == "1" || error("this version of holdsup prints results that this package can't read")
    errors = String["$(e["file"]):$(e["line"]): $(e["message"])" for e in report["errors"]]
    isempty(errors) || error(join(errors, "\n"))
    isempty(report["results"]) && error("holdsup found no contracts")
    return Rule[Rule(r["id"], r["ok"] === true, r["message"]) for r in report["results"]]
end
