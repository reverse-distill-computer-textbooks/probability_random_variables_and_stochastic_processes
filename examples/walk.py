"""Exact first-hit histogram for a bounded-horizon fair walk."""

def first_hits(n: int, target: int) -> list[int]:
    live = {0: 1}
    hits = [0] * (n + 1)
    for t in range(1, n + 1):
        upcoming = {}
        for x, count in live.items():
            for y in (x - 1, x + 1):
                if y == target:
                    # Every unseen suffix extends this stopped prefix.
                    hits[t] += count * (1 << (n - t))
                else:
                    upcoming[y] = upcoming.get(y, 0) + count
        live = upcoming
    assert sum(hits) + sum(live.values()) == 1 << n
    return hits

def brute(n: int, target: int) -> list[int]:
    hits = [0] * (n + 1)
    for mask in range(1 << n):
        x = 0
        for j in range(n):
            x += 1 if mask & (1 << j) else -1
            if x == target:
                hits[j + 1] += 1
                break
    return hits

if __name__ == "__main__":
    cases = 0
    for n in range(13):
        for target in range(1, n + 3):
            assert first_hits(n, target) == brute(n, target)
            cases += 1
    result = first_hits(4, 2)
    assert result == [0, 0, 4, 0, 2]
    print(f"walk_cases={cases} target2_horizon4_first_hit={sum(result)}/16")
