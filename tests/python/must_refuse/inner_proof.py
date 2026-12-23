from holdsup import contract, floats, ints, lists

from inner import (
    annotation_that_fails,
    closure_changes_a_list,
    closure_changes_a_variable,
    decorated,
    default_value,
    ends_early,
    ends_early_by_hand,
    given_twice,
    inner_generator,
    list_is_replaced,
    method_in_a_comprehension,
    method_in_a_condition,
    method_in_a_loop,
    method_of_an_argument,
    method_of_none,
    method_passed_on,
    name_with_two_meanings,
    one_of_two,
    recursive,
    returns_a_function,
    second_name,
    shares_through_a_closure,
    shares_through_next,
    shares_through_two,
    sorted_by_itself,
    sorts_by_nan,
    sorts_by_text,
    value_of_append,
)

contract(list_is_replaced, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(method_in_a_loop, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(method_in_a_condition, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(method_of_an_argument, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(second_name, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(method_passed_on, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(value_of_append, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(method_in_a_comprehension, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(shares_through_a_closure, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(shares_through_two, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(shares_through_next, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(closure_changes_a_list, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(closure_changes_a_variable, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(default_value, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(recursive, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(decorated, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(returns_a_function, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(one_of_two, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(given_twice, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(inner_generator, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(annotation_that_fails, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(name_with_two_meanings, inputs={"x": ints(0, 5), "xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(ends_early, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(ends_early_by_hand, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(sorted_by_itself, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(sorts_by_nan, inputs={"xs": lists(floats(), max=2)}, ensures={"is itself": lambda result: result == result})

contract(sorts_by_text, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(method_of_none, inputs={"xs": lists(ints(0, 5), max=1)}, ensures={"is itself": lambda result: result == result})
