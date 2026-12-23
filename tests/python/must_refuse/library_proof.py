from holdsup import contract, floats, ints, lists

from library import (
    adds_to_the_group,
    beyond_the_end,
    bisect_with_key,
    chained,
    from_the_end,
    generator_in_a_variable,
    group_after_the_loop,
    groups,
    groups_by_key,
    groups_nan,
    grows_after_iter,
    grows_in_a_slice,
    grows_in_groups,
    half,
    inserts,
    iterator_in_a_loop,
    last_two,
    low_is_a_float,
    next_of_a_list,
    next_of_a_variable,
    slice_of_a_generator,
    slice_of_an_iterator,
    slice_with_step,
    two_at_a_time,
    two_iterators,
    until,
)

contract(half, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(last_two, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(chained, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(from_the_end, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(beyond_the_end, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(low_is_a_float, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(bisect_with_key, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(inserts, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(groups, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(group_after_the_loop, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(adds_to_the_group, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(groups_by_key, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(groups_nan, inputs={"xs": lists(floats(), max=2)}, ensures={"is itself": lambda result: result == result})

contract(slice_of_a_generator, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(slice_with_step, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(slice_of_an_iterator, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(grows_in_a_slice, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(grows_in_groups, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(grows_after_iter, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(next_of_a_variable, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(two_at_a_time, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(next_of_a_list, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(iterator_in_a_loop, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(generator_in_a_variable, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(two_iterators, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(until, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})
