struct Box
    width::Int
    height::Int
end

apply_discount(price, off) = max(0, price - off)

half(x) = x / 2

kind(x) = isnan(x) ? :nan : isinf(x) ? :infinite : x === -0.0 ? :minus_zero : :finite

following(n) = n + 1

total(xs) = sum(xs; init = 0)

area(box::Box) = box.width * box.height

greeting(name::Union{String,Nothing}) = name === nothing ? "Hello" : "Hello, $name"

# Empties the list that it was given.
function drain!(xs::Vector{Int})
    n = length(xs)
    empty!(xs)
    return n
end

function noisy(n)
    println("to standard output")
    write(stdout, "{}\n")
    run(Sys.iswindows() ? `cmd /c echo from a child process` : `echo from a child process`)
    return eof(stdin) ? n : -1
end

divide(a, b) = div(a, b)

swap((a, b)) = (b, a)

spend(balance, amount) = balance - amount

echo(v) = v
