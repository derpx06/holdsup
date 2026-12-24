import { array, bigint, contract, int, number, oneOf, tuple } from "holdsup";
import {
  backToNumber, bothMissing, boxed, byAnother, compares, cube, endless, fraction, halfOfOne, halves, inBase, known, largeBigint, largeSquare,
  letters, notANumber, nothingOrText, numberOrText, ofItsOwn, ofList, ofListInList, ofObject, oftenLess, order, otherLetters, otherSpaces, powerOfTwo,
  restOfText, restOfTwo, rounded, sharedRest, splicesLate, splicesMany, splicesWhatItGot, spreadLetters, tagged, taken, tenth, textLikeANumber, tooLarge, upperOfDigits,
} from "./texts";

const x = int(0, 1_000_000);
contract(fraction, { inputs: { x: number(0, 9) }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(rounded, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(notANumber, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(tooLarge, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(largeBigint, { inputs: { x: bigint(0n, 9n) }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(inBase, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(ofList, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(ofListInList, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(ofObject, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(ofItsOwn, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(boxed, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(numberOrText, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(otherLetters, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(otherSpaces, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(upperOfDigits, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(order, { inputs: { x }, ensures: { "a boolean": (r) => r === true || r === false } });
contract(compares, { inputs: { x }, ensures: { "a number": (r) => r === r } });
contract(taken, { inputs: { x }, ensures: { "two": (r) => r === 2 } });
contract(backToNumber, { inputs: { x }, ensures: { "twice": (r, { x }) => r === 2 * x } });
contract(halfOfOne, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(halves, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(letters, { inputs: { x }, ensures: { "at most 7": (r) => r <= 7 } });
contract(spreadLetters, { inputs: { x }, ensures: { "at most 7": (r) => r <= 7 } });
contract(bothMissing, { inputs: { x: int(0, 5) }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(nothingOrText, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(oftenLess, { inputs: { x }, ensures: { "an even length": (r) => r.length % 2 === 0 } });
contract(endless, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(known, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(tagged, { inputs: { x }, ensures: { "isn't empty": (r) => r.length > 0 } });
contract(cube, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(powerOfTwo, { inputs: { x: int(0, 9) }, ensures: { "at least 1": (r) => r >= 1 } });
contract(tenth, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(largeSquare, { inputs: { x }, ensures: { "not negative": (r) => r >= 0 } });
contract(byAnother, { inputs: { x, y: int(2, 3) }, ensures: { "not negative": (r) => r >= 0 } });
contract(restOfText, { inputs: { word: oneOf("ab", "cde") }, ensures: { "2 or 3": (r) => r > 1 } });
contract(restOfTwo, { inputs: { two: tuple(x, x) }, ensures: { "not negative": (r) => r >= 0 } });
contract(sharedRest, { inputs: { list: array(x, { max: 3 }) }, ensures: { "one more": (r, { list }) => r === list.length + 1 } });
contract(textLikeANumber, { inputs: { x }, ensures: { "always": (r) => r } });
contract(splicesWhatItGot, { inputs: { xs: array(x, { max: 3 }) }, ensures: { "not negative": (r) => r >= 0 } });
contract(splicesLate, { inputs: { xs: array(x, { max: 3 }) }, ensures: { "not negative": (r) => r >= 0 } });
contract(splicesMany, { inputs: { xs: array(x, { max: 3 }) }, ensures: { "any": (r) => r.length >= 0 } });
