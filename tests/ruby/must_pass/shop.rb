def apply_discount(price, off) = [0, price - off].max

def half(x) = x / 2

def kind(x)
  return "nan" if x.nan?
  return "infinite" if x.infinite?

  x.zero? && 1 / x < 0 ? "minus zero" : "finite"
end

def following(n) = n + 1

def total(xs) = xs.sum

def area(box) = box[:width] * box[:height]

def greeting(name: nil) = name ? "Hello, #{name}" : "Hello"

# Empties the list that it was given.
def drain(xs)
  n = 0
  n += 1 while xs.shift
  n
end

def noisy(n)
  puts "to standard output"
  $stdout.write("{}\n")
  STDOUT.puts("null")
  system("echo from a child process")
  gets.nil? ? n : -1
end

def divide(a, b) = a / b

def swap(pair) = pair.reverse

def spend(balance, amount) = balance - amount

def echo(v) = v
