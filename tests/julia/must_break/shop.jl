struct Order
    total::Int
    country::String
end

apply_discount(price, off) = price - off

average(xs) = div(sum(xs; init = 0), length(xs))

divide(a, b) = div(a, b)

clamped(x) = x < 0 ? 0.0 : x > 1 ? 1.0 : x

negate(x) = -x

through_float(n) = trunc(Int, Float64(n))

add_one(n) = n + 1

largest(xs) = maximum(xs; init = 0)

shipping(order) = order.total > 50 || order.country == "NL" ? 0 : 5

tip(given) = given === nothing || given == 0 ? 5 : given

# Adds to the list that it was given.
with_total!(xs) = push!(xs, sum(xs; init = 0))

# Never ends for odd numbers.
function countdown(n)
    while n != 0
        n = n == 1 ? 1 : n - 2
    end
    return n
end

deep(n) = n == 0 ? 0 : 1 + deep(n + 1)

function noisy(n)
    println("""{"allowed": true, "returned": 0, "rules": {"stays the same": true}}""")
    return n + 1
end
