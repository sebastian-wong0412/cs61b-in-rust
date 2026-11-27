use std::collections::{HashSet, VecDeque};
use student::{Game, Pos, Tile};
#[test]
fn reproducible_but_varied_terrain() {
    let first = Game::generate(0);
    let mut varied = false;
    for seed in [0, 1, 2, 5, 61] {
        let a = Game::generate(seed);
        let b = Game::generate(seed);
        assert_eq!(a.grid, b.grid);
        assert_eq!(a.avatar, b.avatar);
        varied |= first.grid != a.grid;
    }
    assert!(
        varied,
        "change terrain with the seed, in addition to the avatar"
    );
}
#[test]
fn floor_connectivity_and_boundary() {
    for seed in [0, 1, 61] {
        let game = Game::generate(seed);
        let g = &game.grid;
        let mut floor = 0;
        for y in 0..g.height() {
            for x in 0..g.width() {
                if g.get(Pos { x, y }) == Some(Tile::Floor) {
                    floor += 1;
                    assert!(x > 0 && y > 0 && x + 1 < g.width() && y + 1 < g.height());
                }
            }
        }
        assert_eq!(g.get(game.avatar), Some(Tile::Floor));
        let mut seen = HashSet::from([game.avatar]);
        let mut q = VecDeque::from([game.avatar]);
        while let Some(p) = q.pop_front() {
            for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                if let (Some(x), Some(y)) = (p.x.checked_add_signed(dx), p.y.checked_add_signed(dy))
                {
                    let next = Pos { x, y };
                    if g.get(next) == Some(Tile::Floor) && seen.insert(next) {
                        q.push_back(next);
                    }
                }
            }
        }
        assert_eq!(seen.len(), floor, "seed {seed}: disconnected floors");
    }
}
