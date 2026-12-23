def apply_discount(price, off) = price - off

def average(xs) = xs.sum / xs.length

def divide(a, b) = a / b

def clamp(x)
  return 0.0 if x < 0
  return 1.0 if x > 1

  x
end

def negate(x) = -x

def through_float(n) = n.to_f.to_i

def largest(xs)
  best = 0
  xs.each { |x| best = x if x > best }
  best
end

def shipping(order) = order[:total] > 50 || order[:country] == "NL" ? 0 : 5

def tip(given) = given.nil? || given.zero? ? 5 : given

# Adds to the list that it was given.
def with_total(xs) = xs << xs.sum

# Never ends for odd numbers.
def countdown(n)
  n -= 2 while n != 0
  n
end

def noisy(n)
  puts '{"allowed": true, "returned": 0, "rules": {"stays the same": true}}'
  n + 1
end

def following(n) = n + 1
