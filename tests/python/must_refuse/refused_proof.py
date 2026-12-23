from holdsup import contract, floats, ints, lists, one_of, record, tuples

from refused import (
    Box,
    Cart,
    Entry,
    Money,
    Plain,
    adds_in_place,
    asynchronous,
    big_division,
    changes_argument,
    changes_attribute,
    changes_dict,
    changes_row,
    compares_money,
    decorated,
    deletes,
    evaluates,
    even,
    float_power,
    float_power,
    generator,
    grows_while_looping,
    ignores_a_field,
    import_inside,
    inverse,
    joins_text,
    lazy_generator,
    loops_over_text,
    makes_text,
    matches_shape,
    method_with_side_effects,
    nan_in_list,
    nested_name,
    never_yields,
    outside,
    power,
    prints,
    raises_with_work,
    reads_cart,
    reads_changed_global,
    reads_name_bound_twice,
    reads_plain,
    recursive,
    reverses_with_none,
    rolls,
    rounds_digits,
    same_object,
    second_name,
    second_name_in_tuple,
    set_comprehension,
    sets_argument_item,
    shadowed_len,
    shared_rows,
    sine,
    sorts_nan,
    star_args,
    star_call,
    sums_floats,
    text_of_a_float,
    text_of_a_number,
    text_to_number,
    through_a_call,
    tries,
    two_names_at_once,
    unknown_power,
    unpacks_star,
    uses_set,
    uses_with,
    walrus,
    walrus_after,
    writes_global,
)

contract(asynchronous, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(generator, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(never_yields, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(writes_global, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(reads_changed_global, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(reads_name_bound_twice, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(tries, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(uses_with, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(decorated, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(star_args, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(star_call, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(makes_text, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(joins_text, inputs={"kind": one_of("a", "b")}, ensures={"is itself": lambda result: result == result})

contract(recursive, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(even, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(changes_argument, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(sets_argument_item, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(adds_in_place, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(second_name, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(second_name_in_tuple, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(two_names_at_once, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(through_a_call, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(shared_rows, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(changes_row, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(grows_while_looping, inputs={"n": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(changes_attribute, inputs={"b": record(Box, value=ints(0, 5))}, ensures={"is itself": lambda result: result == result})

contract(changes_dict, inputs={"d": record(dict, a=ints(0, 5))}, ensures={"is itself": lambda result: result == result})

contract(method_with_side_effects, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(power, inputs={"x": ints(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(float_power, inputs={"x": floats(0, 5)}, ensures={"is itself": lambda result: result == result})

contract(sine, inputs={"x": floats(0, 1)}, ensures={"is itself": lambda result: result == result})

contract(rounds_digits, inputs={"x": floats(0, 9)}, ensures={"is itself": lambda result: result == result})

contract(sums_floats, inputs={"xs": lists(floats(0, 1), max=3)}, ensures={"is itself": lambda result: result == result})

contract(nan_in_list, inputs={"x": floats()}, ensures={"is itself": lambda result: result == result})

contract(sorts_nan, inputs={"xs": lists(floats(), max=2)}, ensures={"is itself": lambda result: result == result})

contract(big_division, inputs={"a": ints()}, ensures={"is itself": lambda result: result == result})

contract(shadowed_len, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(rolls, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(outside, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(prints, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(uses_set, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(set_comprehension, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(lazy_generator, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(walrus, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(float_power, inputs={"x": ints(1, 5)}, ensures={"is itself": lambda result: result == result})

contract(inverse, inputs={"x": ints(1, 5)}, ensures={"is itself": lambda result: result == result})

contract(text_of_a_float, inputs={"x": ints(1, 5)}, ensures={"is itself": lambda result: result == result})

contract(text_of_a_number, inputs={"x": ints(1, 5)}, ensures={"is itself": lambda result: result == result})

contract(text_to_number, inputs={"x": ints(1, 5)}, ensures={"is itself": lambda result: result == result})

contract(unknown_power, inputs={"x": ints(1, 5)}, ensures={"is itself": lambda result: result == result})

contract(walrus_after, inputs={"x": ints(1, 5)}, ensures={"is itself": lambda result: result == result})

contract(deletes, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(same_object, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(evaluates, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(raises_with_work, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(reads_cart, inputs={"cart": record(Cart, items=lists(ints(), max=2))}, ensures={"is itself": lambda result: result == result})

contract(compares_money, inputs={"a": record(Money, cents=ints(0, 5)), "b": record(Money, cents=ints(0, 5))}, ensures={"is itself": lambda result: result == result})

contract(reads_plain, inputs={"p": record(Plain, x=ints(0, 5))}, ensures={"is itself": lambda result: result == result})

contract(import_inside, inputs={"x": ints(-5, 5)}, ensures={"is itself": lambda result: result == result})

contract(loops_over_text, inputs={"kind": one_of("a", "b")}, ensures={"is itself": lambda result: result == result})

contract(unpacks_star, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(nested_name, inputs={"xs": lists(ints(0, 5), min=1, max=3)}, ensures={"is itself": lambda result: result == result})

contract(matches_shape, inputs={"p": tuples(ints(0, 3), ints(0, 3))}, ensures={"is itself": lambda result: result == result})

contract(ignores_a_field, inputs={"entry": record(Entry, key=ints(0, 5), seen=ints(0, 5))}, ensures={"is different": lambda result: not result, "is the same": lambda result: result})

contract(reverses_with_none, inputs={"xs": lists(ints(), max=2)}, ensures={"is itself": lambda result: result == result})
