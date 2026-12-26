import edges as e
from holdsup import contract, floats, ints, lists, optional, texts

SCORES = lists(optional(ints(0, 9)), max=3)
FEW = {"text": texts(max=3), "n": ints(0, 3)}
CHOICE = {"text": texts(max=3), "n": ints(0, 1)}

contract(e.highest, inputs={"scores": SCORES}, ensures={"a number": lambda result: result is not None}, may_raise=lambda scores: None in scores)
contract(e.lowest, inputs={"scores": SCORES, "other": ints(0, 9)}, ensures={"a number": lambda result: result is not None}, may_raise=lambda scores: None in scores)
contract(e.last_name, inputs={"names": lists(optional(texts(max=2)), min=1, max=3)}, ensures={"a name": lambda result: result is not None}, may_raise=lambda names: None in names)
contract(e.first_of_part, inputs={"scores": SCORES}, ensures={"a number": lambda result: result is not None, "ok: small": lambda result: result is None or result < 10})
contract(e.only_one, inputs={"score": optional(ints(0, 9))}, ensures={"a number": lambda result: result is not None, "ok: itself": lambda score, result: result == score})
contract(e.picked, inputs={"scores": SCORES}, ensures={"a number": lambda result: result is not None}, may_raise=lambda scores: None in scores or not scores)
contract(e.of_pairs, inputs={"a": optional(ints(0, 9)), "b": ints(0, 9)}, ensures={"a number": lambda result: result is not None, "ok: itself": lambda a, result: result == a})
contract(e.not_a_number, inputs={"x": floats()}, ensures={"a number": lambda result: result == result})
contract(e.filled, inputs={"n": ints(0, 3)}, ensures={"ok: not below 64 bits": lambda n: n == 0, "longer": lambda result: len(result) > 2})
contract(e.on_the_left, inputs=FEW, ensures={"ok: not below 64 bits": lambda n: n == 0, "longer": lambda text, result: len(result) > len(text)})
contract(e.on_the_right, inputs=FEW, ensures={"ok: not below 64 bits": lambda n: n == 0, "longer": lambda text, result: len(result) > len(text)})
contract(e.in_the_middle, inputs=FEW, ensures={"ok: not below 64 bits": lambda n: n == 0, "longer": lambda text, result: len(result) > len(text)})
contract(e.parted, inputs=FEW, ensures={"ok: not above 64 bits": lambda n: n == 0, "one": lambda result: len(result) == 1})
contract(e.all_parts, inputs=FEW, ensures={"ok: not below 64 bits": lambda n: n == 0, "one": lambda result: len(result) == 1})
contract(e.far_away, inputs=CHOICE, ensures={"ok: a text": lambda n: n == 1, "found": lambda result: result >= 0})
contract(e.at_the_end, inputs=CHOICE, ensures={"ok: a text": lambda n: n == 1, "at 1": lambda result: result == 1})
contract(e.many, inputs=CHOICE, ensures={"ok: a text": lambda n: n == 1, "some": lambda result: result > 0})
contract(e.begins, inputs=CHOICE, ensures={"ok: a text": lambda n: n == 1, "it does": lambda result: result})
contract(e.ends, inputs=CHOICE, ensures={"ok: a text": lambda n: n == 1, "it does": lambda result: result})
contract(e.open_format, inputs={"n": ints(0, 9)}, ensures={"ok: not 1": lambda n: n != 1, "a digit": lambda result: result == "1"})
contract(e.closed_format, inputs={"n": ints(0, 9)}, ensures={"ok: not 1": lambda n: n != 1, "a digit": lambda result: result == "1"})
contract(e.unknown_conversion, inputs={"n": ints(0, 9)}, ensures={"ok: not 1": lambda n: n != 1, "a digit": lambda result: result == "1"})
