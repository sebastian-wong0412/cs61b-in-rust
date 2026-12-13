"""Short, reproducible numeric checkpoints for written units.

Each item has a stable ID. Wording and marking are derived from the same small
instance so that a learner can reproduce a failure on paper.
"""
import hashlib
from random import Random

QUIZ_TOPICS = ("loop", "tick", "ring", "growth", "chain", "deque", "ring",
               "union", "grid", "bst", "bucket", "heap", "dag", "paths",
               "rank", "index", "stable", "partition", "save", "walk",
               "prefix", "index")
DISCUSSION_TOPICS = ("loop", "slice", "chain", "ring", "cursor", "union",
                     "growth", "bst", "dag", "paths", "bucket", "bucket",
                     "stable", "radix")
# These checkpoints refer to the handout itself. Keep IDs stable across wording changes.
HANDOUT_CHECKS = {
    "hw05": [
        ("prefix-reads", "1 · For n = 4, how many element reads do the growing prefixes perform?", sum(range(1, 5))),
        ("one-half", "2 · At n = 8, how many internal comparisons does search A make?", 3),
        ("both-halves", "2 · At n = 8, how many internal comparisons does search B make?", 7),
        ("resize-copies", "3 · Across 17 pushes, how many existing elements are copied?", 1 + 2 + 4 + 8 + 16),
        ("union-depth", "4 · What is the minimum component size that can contain a depth-three node?", 2**3),
    ],
    "hw07": [
        ("append-writes", "1 · Count all writes during nine appends, including the nine new elements.", 9 + 1 + 2 + 4 + 8),
        ("hops-to-t", "3 · How many edges are on a minimum-hop path from S to T?", 2),
        ("cost-to-t", "3 · What is the minimum total weight from S to T?", 2 + 1 + 1),
        ("bst-edges", "4 · What is the ordinary BST height in edges?", 2),
        ("restore-three", "5 · With start 0 and end 3, how many vertices does the restored path contain?", 3),
    ],
    "hw10": [
        ("grid-moves", "2 · How many moves does a shortest path to T take?", 5),
        ("shared-words", "3 · With k = 0, how many words survive the intersection?", 2),
        ("positive-words", "3 · With k = 5 and the original counts, how many words appear?", 1),
        ("byte-passes", "4 · How many byte passes sort a 16-bit ID?", 2),
        ("merge-weight", "5 · How many data bits does the Huffman encoding need, excluding headers?", 2 + 4 + 8),
    ],
    "mid1": [
        ("ring-front", "2 · Immediately after popping u, what is the physical head index?", 3),
        ("ring-after-growth", "2 · Just after the final push, which physical slot holds z?", 4),
        ("split-first", "3 · With k = 1, what is the first value of the returned chain?", 5),
        ("shifts", "4 · For n = 5, how many existing elements does mutant B shift during a complete drain?", sum(range(5))),
    ],
    "mid2": [
        ("compression", "1 · How many parent links does find(7) follow before compression?", 3),
        ("tree-probe", "2 · How many stored keys does a lookup for 24 compare against after 25 is inserted?", 3),
        ("prefix-ca", "3 · How many completions does the prefix ca have?", 3),
        ("distance-e", "4 · What is the shortest distance from A to E?", 2 + 1 + 5 + 2),
        ("cables", "4 · What total weight does Kruskal accept?", 1 + 2 + 2 + 5),
        ("bfs-level", "5 · What level does vertex 4 receive?", 2),
    ],
    "final": [
        ("ring-bound", "1 · Which logical index does the lower bound for 7 return?", 3),
        ("key-offset", "2 · What is the starting output offset of key 2, counting from zero?", 3),
        ("qualifying", "3 · How many words qualify when k = 8?", 4),
        ("encoded-bits", "5 · How many data bits are in the Huffman payload?", 3 + 7 + 15),
        ("fixed-bits", "5 · How many bits are in the fixed-width payload?", 2 * 15),
        ("decision-tree", "6b · What whole-number lower bound follows from the 5! leaves?", 7),
    ],
    "p4b": [
        ("crane-senses", "1 · In the local fixture, how many starting IDs contain crane?", 2),
        ("shared-ids", "3 · How many reachable IDs do bird and machine have in common?", 0),
        ("shared-spellings", "3 · How many distinct words do bird and machine have in common?", 2),
    ],
    "p5a": [
        ("top-row", "2 · In the 36 by 22 practice grid, what is the y coordinate of the top row?", 22 - 1),
        ("room-floor", "2 · How many floor tiles are inside the practice room's wall?", (26 - 6 + 1) * (14 - 5 + 1)),
        ("wall-stop", "2 · Starting at (7, 7), what is x after two attempts to move left?", 6),
    ],
}

TOPICS = {
    **{f"quiz{i:02}": [t] for i, t in enumerate(QUIZ_TOPICS, 1)},
    **{f"d{i:02}": [t] for i, t in enumerate(DISCUSSION_TOPICS, 1)},
}
UNITS = TOPICS.keys() | HANDOUT_CHECKS.keys()


def questions(unit):
    if unit in HANDOUT_CHECKS:
        return HANDOUT_CHECKS[unit].copy()
    seed = int.from_bytes(hashlib.sha256(unit.encode()).digest()[:8], "big")
    rng = Random(seed)
    items = []
    for topic in TOPICS[unit]:
        n, extra = rng.randint(4, 9), rng.randint(2, 5)
        last = 2 ** n
        bank = {
            "loop": [(f"A Rust loop runs for step in 0..{n}. How many times does its body run?", n),
                     (f"A display prints {extra} stars on each of {n} lines. How many stars appear?", n*extra)],
            "cursor": [(f"A cursor visits slots 0, 2, 4, ... in an array of {2*n} items. How many values can it return?", n),
                       (f"After visiting slot {2*extra} it takes one more step of two in a sufficiently long array. What slot is next?", 2*extra+2)],
            "save": [(f"A save records {n} changed tiles. After loading, the player changes {extra} other tiles. How many changed tiles should the next save remember?", n+extra),
                     (f"A counter starts at {n}. Two turns occur, the game is saved and loaded, then {extra} more turns occur. What is the counter now?", n+2+extra)],
            "walk": [(f"On an empty grid, from (0,0) walk to ({n},{extra}) using orthogonal unit moves. Minimum move count?", n+extra),
                     (f"A shortest route takes {n} moves. How many positions does its path include when you list both endpoints?", n+1)],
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
