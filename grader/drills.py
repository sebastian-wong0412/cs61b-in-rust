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
        ("one-half", "2 · At n = 8, how many comparisons does search A make?", 3),
        ("both-halves", "2 · At n = 8, how many comparisons does search B make?", 7),
        ("resize-copies", "3 · Across 17 pushes, how many old items get copied?", 1 + 2 + 4 + 8 + 16),
        ("union-depth", "4 · How many items must a group have at a minimum if one node is three links below the root?", 2**3),
    ],
    "hw07": [
        ("append-writes", "1 · Count all writes during nine appends, including the nine new elements.", 9 + 1 + 2 + 4 + 8),
        ("hops-to-t", "3 · What is the fewest edges you can follow from S to T?", 2),
        ("cost-to-t", "3 · What is the minimum total weight from S to T?", 2 + 1 + 1),
        ("bst-edges", "4 · How tall is the ordinary BST if you count edges?", 2),
        ("restore-three", "5 · With start 0 and end 3, how many vertices are on the path, including both endpoints?", 3),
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
        ("decision-tree", "6b · With 5! possible orders, what is the smallest number of comparisons the tree must allow in the worst case?", 7),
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
            "loop": [(f"In Rust, how many times does the loop for step in 0..{n} run?", n),
                     (f"A display prints {extra} stars on each of {n} lines. How many stars appear?", n*extra)],
            "cursor": [(f"A cursor visits slots 0, 2, 4, ... in an array of {2*n} items. How many values can it return?", n),
                       (f"Now try a longer array. If you visit every other slot and just saw slot {2*extra}, which slot comes next?", 2*extra+2)],
            "save": [(f"A save records {n} changed tiles. After loading, the player changes {extra} other tiles. How many changed tiles should the next save remember?", n+extra),
                     (f"A counter starts at {n} and goes up by one each turn. You take two turns, save, reload and take {extra} more. What does it read?", n+2+extra)],
            "walk": [(f"You're at (0, 0) on an empty grid. You can move one square up, down, left or right. What's the fewest moves to ({n}, {extra})?", n+extra),
                     (f"A shortest route takes {n} moves. How many positions does its path include when you list both endpoints?", n+1)],
            "slice": [(f"A slice has {n} items. Starting at index 0, how many different positions can you read?", n),
                      (f"How many items do you get from 1..{n} if the last number is excluded?", n-1)],
            "tick": [(f"A grain starts in row 1. It falls one row per tick and the row number increases as it falls. Which row is it in after {extra} ticks?", 1+extra),
                     (f"{n} stationary grains each have one update per tick. How many updates in {extra} ticks?", n*extra)],
            "ring": [(f"A ring has {n+extra} slots numbered from 0. The first item is in slot {n} and there are {extra} items. Which slot would the next push at the back use?", 0),
                     ("Start with the same ring. Remove the front item once. Which slot now holds the first item?", (n+1)%(n+extra))],
            "growth": [(f"Start with one full slot. Each time the array fills up, double its capacity. How many old items have you moved by the time you reach {last} slots?", last-1),
                       ("How many times did you double the capacity?", n)],
            "chain": [(f"A singly linked chain holds {n} nodes. How many next links point to another node?", n-1),
                      (f"From its first node, how many next links must you follow to reach index {min(n, extra)-1}?", min(n, extra)-1)],
            "deque": [(f"Start with an empty deque. Add {n} items at the back and {extra} at the front. Remove two. How many are left?", n+extra-2),
                      (f"Start over. Add the numbers 0 through {n-1} at the back in order. Remove the first item twice. What's at the front now?", 2)],
            "union": [(f"Start with {n+extra} separate groups. Join two different groups at a time. After {extra} joins, how many groups remain?", n),
                      ("Repeat the last join with the same two sites. How many fewer groups are there now?", 0)],
            "grid": [(f"Each row has {n} cells. Number them left to right, row by row, starting at 0. What number goes in row 2, column 1 if both rows and columns start at 0?", 2*n+1),
                     (f"All sites on a {n} by {n} board start closed. Open the left column, then open the bottom-left site again. How many sites are open?", n)],
            "bst": [(f"Insert {n} different keys in increasing order into an empty, unbalanced BST. What's its height, counting nodes?", n),
                    ("How many keys do you compare when you look up the last key you inserted?", n)],
            "bucket": [(f"A key has hash {n+extra}. With {n} buckets numbered from 0, which bucket do you get by taking the remainder?", (n+extra)%n),
                       (f"There are {n} different keys in one bucket. If you check them one at a time for a key that isn't there, how many comparisons do you make?", n)],
            "heap": [(f"In a zero-based binary heap, what is the left child index of {n} (assuming it exists)?", 2*n+1),
                     (f"What is the parent index of {2*n+2}?", n)],
            "dag": [(f"S points to {n} different vertices. Each points to T. There are no other arrows. Including S, how many distinct vertices can you reach from S?", n+2),
                    ("What's the fewest edges you need to follow to get from S to T?", 2)],
            "paths": [(f"You can travel either way along each road. AB costs {n}, BC costs 1 and AC costs {n}. What's the cheapest trip from A to C?", n),
                      ("What is the minimum spanning tree weight?", n+1)],
            "rank": [(f"A word occurs {n} times in one year and {extra} in the next. Which total is used to rank it across both years?", n+extra),
                     (f"You ask for {n+extra} words, but only {extra} have a positive count. How many words should P4D return?", extra)],
            "index": [(f"A search returns {n} records. Each has {extra} fields. How many fields do you print altogether?", n*extra),
                      (f"A map has {n} keys. You update two values and add one new key. How many keys does the map have now?", n+1)],
            "stable": [(f"One record with key 0 follows {n} records with key 1. How many records must insertion sort shift to insert that final record?", n),
                       (f"All {n} records have the same key. Their IDs start in order from 1 to {n}. Which ID comes last after a stable sort?", n)],
            "partition": [(f"After partitioning, {n} keys are smaller than the pivot, {extra} match it and 2 are larger. Starting at index 0, at which index does the larger group begin?", n+extra),
                          ("How many keys are in the smaller and larger groups combined?", n+2)],
            "radix": [(f"Each key has {extra} bytes. If you sort by one byte per pass, how many passes do you need?", extra),
                      (f"Each pass places each of the {n} records once. How many placements do you make in total?", n*extra)],
            "prefix": [(f"Use A = 0, B = 10 and C = 11. How many bits do you need for {n} copies of A followed by {extra} copies of C?", n+2*extra),
                       ("You reach one leaf per symbol as you decode the message. How many times do you reach a leaf?", n+extra)],
        }
        for i, (prompt, value) in enumerate(bank[topic], 1):
            items.append((f"{topic}-{i}", prompt, value))
    return items
