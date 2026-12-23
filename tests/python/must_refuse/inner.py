"""Functions and methods as values, in ways that can't be followed exactly."""


def list_is_replaced(n):
    # `append` still belongs to the first list.
    xs = [n]
    append = xs.append
    xs = []
    append(1)
    return xs


def method_in_a_loop(n):
    # In the second turn, `append` belongs to the list of the first.
    for i in range(2):
        xs = [i]
        if i == 0:
            append = xs.append
        append(n)
    return xs


def method_in_a_condition(n):
    xs = [n]
    if n > 2:
        append = xs.append
        append(1)
    return xs


def method_of_an_argument(xs):
    append = xs.append
    append(1)
    return xs


def second_name(n):
    xs = [n]
    ys = xs
    append = xs.append
    append(1)
    return ys


def method_passed_on(n):
    xs = [n]
    append = xs.append
    return list(map(append, [1, 2]))


def value_of_append(n):
    xs = [n]
    append = xs.append
    return append(1)


def method_in_a_comprehension(n):
    xs = [n]
    append = xs.append
    [append(i) for i in range(2)]
    return xs


def shares_through_a_closure(n):
    xs = [n]

    def get():
        return xs

    ys = get()
    xs.append(1)
    return ys


def shares_through_two(n):
    xs = [n]
    same = lambda ys: ys
    get = lambda: same(xs)
    ys = get()
    xs.append(1)
    return ys


def shares_through_next(n):
    xs = [n]
    ys = next(xs for _ in range(1))
    xs.append(1)
    return ys


def closure_changes_a_list(n):
    xs = []

    def add(x):
        xs.append(x)

    add(n)
    return xs


def closure_changes_a_variable(n):
    def add():
        nonlocal n
        n += 1

    add()
    return n


def default_value(n):
    f = lambda x=n: x
    n += 1
    return f()


def recursive(n):
    def down(k):
        return 0 if k <= 0 else down(k - 1)

    return down(n)


def decorated(n):
    def twice(f):
        return lambda: f() * 2

    @twice
    def one():
        return 1

    return one()


def returns_a_function(n):
    return lambda: n


def one_of_two(n):
    if n > 2:
        f = lambda: 1
    else:
        f = lambda: 2
    return f()


def given_twice(n):
    f = lambda: 1
    f = lambda: 2
    return f()


def inner_generator(n):
    def numbers():
        yield n

    return next(numbers())


def annotation_that_fails(n):
    def f(x: "int" | None):
        return x

    return f(n)


def name_with_two_meanings(x, xs):
    add = lambda y: x + y
    return [add(1) for x in xs]


def empty(x):
    return next(iter([])) if x == 3 else x


def ends_early(xs):
    # The `StopIteration` for a 3 ends `map` without an error.
    return list(map(empty, xs))


def ends_early_by_hand(xs):
    def check(x):
        if x == 3:
            raise StopIteration
        return True

    return sum(filter(check, xs))


def sorted_by_itself(xs):
    # The list is empty while it is being sorted.
    ys = list(xs)
    ys.sort(key=lambda x: -x if len(ys) > 1 else x)
    return ys


def sorts_by_nan(xs):
    return sorted(xs, key=lambda x: x * 0.0)


def sorts_by_text(xs):
    return sorted(xs, key=lambda x: "a" if x > 2 else "b")


def method_of_none(xs):
    # An AttributeError, even without anything to go through.
    ys = xs if xs else None
    return list(map(ys.index, []))
