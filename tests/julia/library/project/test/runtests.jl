using Holdsup, Test

accept = split(get(ENV, "ACCEPT", "TESTED"))

@testset verbose = true "contracts" begin # without it, the tests would stop at the first rule that fails
    @testset "$(rule.id)" for rule in check_contracts([ENV["PROOFS"]]; accept)
        @test Holdsup.verify(rule)
    end
end
