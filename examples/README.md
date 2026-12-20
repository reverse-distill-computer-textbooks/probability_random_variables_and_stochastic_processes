# First passage in a fair random walk

Start at integer zero. At each tick move one step up or down, independently and with equal probability. For a positive target, count full paths of length $n$ by the **first** time they hit the target. A path that never hits stays outside the histogram; a path that returns to the target is still counted once.

The recurrence advances only unabsorbed prefixes. A prefix first hitting at time $t$ belongs to $2^{n-t}$ full paths, so every histogram bucket has denominator $2^n$. At horizon 4 and target 2, the time-2 and time-4 buckets contain 4 and 2 paths, respectively. Thus 6 of 16 paths ever hit; only 4 of 16 end at 2.

Each implementation checks all 104 horizon/target pairs for horizons 0 through 12, including unreachable targets, against independent enumeration of complete trajectories. The bounded integers here are exact; extend the horizon only after choosing an appropriate integer representation.

```sh
python3 examples/walk.py
rustc --edition=2021 -D warnings examples/walk.rs -o /tmp/papoulis-walk
/tmp/papoulis-walk
```

Expected: `walk_cases=104 target2_horizon4_first_hit=6/16`.
