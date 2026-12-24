include("../json.jl")

"One rule of a contract, already checked."
struct Rule
    id::String
    ok::Bool
    message::String
end

"Fails if the rule does not hold, and says why."
verify(rule::Rule) = rule.ok || error(rule.message)

# The full path of the engine on Windows. A script would be run by cmd.exe, which also runs what comes after an `&` in a path.
function windows_engine(fail, set, path)
    occursin(r"\.(cmd|bat)[. ]*\z"i, set) && fail("HOLDSUP_BIN has to be holdsup.exe itself, not a script")
    name = isempty(set) ? "holdsup" : set
    folders = occursin(r"[/\\:]", name) ? [""] : [f * "/" for f in split(path, ';') if isabspath(f)]
    files = [f * name * e for f in folders for e in ("", ".exe")]
    found = findfirst(f -> endswith(lowercase(f), ".exe") && isfile(f), files)
    return found === nothing ? fail("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.") : abspath(files[found])
end

"""
    check_contracts(paths = []; accept = ["TESTED"])

Checks the proof files in these files and folders, or in the whole package. It throws an error that says what is wrong with every rule that
doesn't pass. So `test/runtests.jl` only has to call it:

    using Holdsup, Test

    @testset "contracts" begin
        @test !isempty(check_contracts(["test"]))
    end

It returns the rules, for a test of its own for each:

    @testset "\$(rule.id)" for rule in check_contracts(["test"])
        @test Holdsup.verify(rule)
    end

A test that passes is no proof. holdsup can only run Julia code on many inputs, which it calls TESTED. `accept` says which verdicts
besides PROVEN pass: BOUNDED, TESTED or UNKNOWN.

It needs holdsup's engine, on PATH or where the environment variable HOLDSUP_BIN says. Paths start at the package's folder, although
`Pkg.test` runs the tests in `test`. Julia remembers no results.
"""
function check_contracts(paths = String[]; accept = ["TESTED"])
    # Also printed, because nobody may read the exception of a task.
    fail(message...) = (println(stderr, message...); error(message...))
    set = get(ENV, "HOLDSUP_BIN", "")
    bin = Sys.iswindows() ? windows_engine(fail, set, get(ENV, "PATH", "")) : isempty(set) ? "holdsup" : set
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
        fail("holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n", e.msg)
    end
    report = try
        read_json(String(take!(out)))
    catch
        nothing
    end
    report isa Dict || fail("holdsup stopped without a result: ", strip(String(take!(err))))
    report["schema"] == "1" || fail("this version of holdsup prints results that this package can't read")
    errors = String["$(e["file"]):$(e["line"]): $(e["message"])" for e in report["errors"]]
    isempty(errors) || fail(join(errors, "\n"))
    left = get(report, "left_out", "0")
    left == "0" || fail("holdsup left out $left proof files, so this would pass without them")
    isempty(report["results"]) && fail("holdsup found no contracts")
    rules = Rule[Rule(r["id"], r["ok"] === true, r["message"]) for r in report["results"]]
    # What holdsup says about files that it didn't check.
    warnings = strip(String(take!(err)))
    isempty(warnings) || @warn warnings
    # Here and not when somebody looks at the result, because nobody has to.
    wrong = filter(rule -> !rule.ok, rules)
    isempty(wrong) || fail(join(["$(rule.id): $(rule.message)" for rule in wrong], "\n"))
    return rules
end
