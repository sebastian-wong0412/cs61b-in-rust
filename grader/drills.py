"""Short, reproducible numeric checkpoints for written units.

Each item has a stable ID. Wording and marking are derived from the same small
instance so that a learner can reproduce a failure on paper.
"""
import hashlib
from random import Random

QUIZ_TOPICS = ("slice", "tick", "ring", "growth", "chain", "deque", "ring",
               "union", "grid", "bst", "bucket", "heap", "dag", "paths",
               "rank", "index", "stable", "partition", "radix", "paths",
               "prefix", "index")
DISCUSSION_TOPICS = ("slice", "slice", "chain", "ring", "stable", "union",
                     "growth", "bst", "dag", "paths", "bucket", "index",
                     "partition", "radix")
UNITS = {
    **{f"quiz{i:02}": [t] for i, t in enumerate(QUIZ_TOPICS, 1)},
    **{f"d{i:02}": [t] for i, t in enumerate(DISCUSSION_TOPICS, 1)},
    "hw05": ["growth", "union"], "hw07": ["bucket", "paths"],
    "hw10": ["stable", "index", "prefix"],
    "mid1": ["slice", "ring", "chain"], "mid2": ["bst", "paths", "bucket"],
    "final": ["index", "radix", "prefix"],
    "p4b": ["dag", "rank"], "p5a": ["grid", "paths"],
}


def questions(unit):
    seed = int.from_bytes(hashlib.sha256(unit.encode()).digest()[:8], "big")
    rng = Random(seed)
    items = []
    for topic in UNITS[unit]:
        n, extra = rng.randint(4, 9), rng.randint(2, 5)
        last = 2 ** n
        bank = {
            "slice": [(f"A slice has {n} items. How many valid zero-based positions exist?", n),
                      (f"How many items are in the half-open slice 1..{n}?", n-1)],
            "tick": [(f"A sand grain starts at row 1 in an empty {n+extra}-row column. Down increases the row by one per tick. Which row after {extra} ticks?", 1+extra),
                     (f"{n} stationary grains each have one update per tick. How many updates in {extra} ticks?", n*extra)],
            "ring": [(f"Capacity {n+extra}, front {n}, length {extra}. Physical back insertion slot?", 0),
                     (f"After one pop_front on that ring, which physical index is the new front?", (n+1)%(n+extra))],
            "growth": [(f"A full array starts at capacity 1, then doubles until reaching {last}. How many old elements are moved in total?", last-1),
                       (f"How many growth operations occurred?", n)],
            "chain": [(f"A singly linked chain holds {n} nodes. How many next links point to another node?", n-1),
                      (f"From its first node, how many next links must you follow to reach index {min(n, extra)-1}?", min(n, extra)-1)],
            "deque": [(f"An empty deque receives {n} back pushes, {extra} front pushes, then two pops. Final length?", n+extra-2),
                      (f"Push integers 0..{n} (exclusive) at the back, then pop the front twice. What value is at the front?", 2)],
            "union": [(f"Start with {n+extra} singleton sets and perform {extra} unions between previously disconnected pairs. Components remaining?", n),
                      ("How many components are removed by repeating the most recent union?", 0)],
            "grid": [(f"In a row-major grid of width {n}, what is the linear ID of (row 2, column 1)?", 2*n+1),
                     (f"An initially closed {n} by {n} grid opens every site in column zero, then opens the bottom-left site again. Open count?", n)],
            "bst": [(f"Insert {n} increasing distinct keys into an empty ordinary BST. Height in nodes?", n),
                    (f"How many key comparisons for a successful search for its last key?", n)],
            "bucket": [(f"Hash output {n+extra} maps into {n} buckets by remainder. Which bucket?", (n+extra)%n),
                       (f"{n} unequal keys all share one sequential bucket. How many equality checks for an absent key with that hash?", n)],
            "heap": [(f"In a zero-based binary heap, what is the left child index of {n} (assuming it exists)?", 2*n+1),
                     (f"What is the parent index of {2*n+2}?", n)],
            "dag": [(f"A directed diamond has {n} middle vertices. Each has an edge from S and an edge to T. Unique reachable vertices from S, including S?", n+2),
                    ("What is the minimum hop distance from S to T?", 2)],
            "paths": [(f"A triangle has undirected weights AB={n}, BC=1, AC={n}. Shortest distance from A to C?", n),
                      ("What is the minimum spanning tree weight?", n+1)],
            "rank": [(f"A word occurs {n} times in one year and {extra} in the next. Which total is used to rank it across both years?", n+extra),
                     (f"Only {extra} candidates have positive totals; k={n+extra}. How many words do you return?", extra)],
            "index": [(f"A range query emits {n} records with {extra} fields each. How many fields are written?", n*extra),
                      (f"A map contains {n} keys. Overwrite two existing keys and insert one new key. Final size?", n+1)],
            "stable": [(f"One record with key 0 follows {n} records with key 1. How many records must insertion sort shift to insert that final record?", n),
                       (f"In a stable sort, {n} items of equal key started in ID order 1 through {n}. Which ID ends last?", n)],
            "partition": [(f"A three-way partition produces {n} smaller keys, {extra} equal keys, and 2 larger keys. Exclusive end of equal interval?", n+extra),
                          ("How many keys belong to the two outer subproblems together?", n+2)],
            "radix": [(f"Each fixed-width key has {extra} bytes. How many one-byte LSD passes sort all keys?", extra),
                      (f"How many record placements across all passes for {n} records?", n*extra)],
            "prefix": [(f"Use A=0, B=10, C=11. Encode {n} copies of A followed by {extra} copies of C. Bit length?", n+2*extra),
                       (f"How many leaves are visited while decoding that complete bitstream?", n+extra)],
        }
        for i, (prompt, value) in enumerate(bank[topic], 1):
            items.append((f"{topic}-{i}", prompt, value))
    return items
