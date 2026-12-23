from holdsup import contract, ints, lists

from values import (
    all_see_the_last_one,
    asks_too_much,
    changes_while_it_is_mapped,
    comes_back,
    deeply_nested,
    dict_with_a_lambda,
    dict_with_a_list,
    dict_with_nan,
    ends_a_loop_over_map,
    ends_a_map,
    gives_a_function,
    gives_a_set,
    is_the_same_function,
    list_in_a_set,
    list_through_a_function,
    method_that_changes,
    named_as_a_key,
    not_a_function,
    order_of_a_set,
    own_equality,
    own_length,
    renamed_field,
    two_that_share,
    type_without_end,
    variable_changes_later,
    wide_bits,
    wide_length,
    wide_shift,
)

contract(variable_changes_later, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(all_see_the_last_one, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(comes_back, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(list_through_a_function, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(changes_while_it_is_mapped, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(gives_a_function, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(gives_a_set, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(is_the_same_function, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(not_a_function, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(ends_a_map, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(ends_a_loop_over_map, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(asks_too_much, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(two_that_share, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(order_of_a_set, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(dict_with_a_list, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(dict_with_a_lambda, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(dict_with_nan, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(list_in_a_set, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(named_as_a_key, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(renamed_field, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(own_equality, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(own_length, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(method_that_changes, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(wide_shift, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(wide_bits, inputs={"x": ints(), "y": ints()}, ensures={"is itself": lambda result: result == result})

contract(wide_length, inputs={"x": ints()}, ensures={"is itself": lambda result: result == result})

contract(type_without_end, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(deeply_nested, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})
