use super::*;
use holdsup::contract;

contract!(assembly, { inputs: { x: 0..=5 }, ensures: |r| { "same": r == x } });
contract!(other_language, { inputs: { x: 0..=5 }, ensures: |r| { "same": r == x } });
contract!(threads, { inputs: { x: 0..=5 }, ensures: |r| { "same": r == x } });
contract!(clock, { inputs: { x: 0..=5 }, ensures: |r| { "same": r == x } });
contract!(environment, { inputs: { x: 0..=5 }, ensures: |r| { "same": r == x } });
contract!(file, { inputs: { x: 0..=5 }, ensures: |r| { "same": r == x } });
contract!(random_order, { inputs: { x: 0..=5 }, ensures: |r| { "same": r == x }, timeout: 10 });
contract!(caught, { inputs: { x: 0..=5 }, ensures: |r| { "small": r <= 3 } });
contract!(simd, { inputs: { x: 0..=5 }, ensures: |r| { "same": r == x } });
contract!(minutes, { inputs: { x: 0.0..=1e3 }, ensures: |r| { "less than an hour": r < 60.0 } });
contract!(angle, { inputs: { x: -1e3..=1e3 }, ensures: |r| { "a circle": (0.0..=360.0).contains(&r) } });
contract!(late, { inputs: { x: 0..=5 }, ensures: |r| { "not above": r <= 100 } });
