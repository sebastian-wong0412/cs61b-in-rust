use std::collections::{HashMap, VecDeque};
use student::{Game, Pos, Tile};

#[test]
fn preview_then_follow_a_shortest_route() {
    let mut game = Game::generate(61);
    let start = game.avatar;
    let mut distance = HashMap::from([(start, 0usize)]);
    let mut queue = VecDeque::from([start]);
    let mut goal = start;
    while let Some(p) = queue.pop_front() {
        goal = p;
        for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let (Some(x), Some(y)) = (p.x.checked_add_signed(dx), p.y.checked_add_signed(dy))
            else {
                continue;
            };
            let next = Pos { x, y };
            if game.grid.get(next) == Some(Tile::Floor) && !distance.contains_key(&next) {
                distance.insert(next, distance[&p] + 1);
                queue.push_back(next);
            }
        }
    }
    assert_ne!(
        goal, start,
        "provide a playable world with a reachable target"
    );
    game.click(goal);
    assert_eq!(game.avatar, start, "the first click must only preview");
    assert!(
        !game.preview.is_empty(),
        "the first click must show a route"
    );
    game.click(goal);
    let mut copy = Game::restore(&game.save().expect("save a committed path"))
        .expect("restore the pending route");
    assert_eq!(copy.avatar, game.avatar);
    let mut moves = 0;
    for _ in 0..(distance[&goal] + 1) * 8 {
        let prev = game.avatar;
        game.tick();
        copy.tick();
        assert_eq!(
            copy.avatar, game.avatar,
            "restored routes must resume on the same tick"
        );
        let steps = game.avatar.x.abs_diff(prev.x) + game.avatar.y.abs_diff(prev.y);
        assert!(steps <= 1, "animate one adjacent move at a time");
        assert_eq!(game.grid.get(game.avatar), Some(Tile::Floor));
        moves += steps;
        if game.avatar == goal {
            break;
        }
    }
    assert_eq!(game.avatar, goal);
    assert_eq!(moves, distance[&goal], "any shortest route is valid");
}

#[test]
fn resume_replays_state() {
    let mut game = Game::generate(61);
    let start = game.avatar;
    for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
        game.move_by(dx, dy);
        if game.avatar != start {
            break;
        }
    }
    assert_ne!(
        game.avatar, start,
        "move to a reachable neighbor before saving"
    );
    let mut copy =
        Game::restore(&game.save().expect("save the live world")).expect("load a valid save");
    assert_eq!(copy.grid, game.grid);
    assert_eq!(
        copy.avatar, game.avatar,
        "restore the position before the next input"
    );
    assert_eq!(copy.seed, game.seed);
    for (dx, dy) in [(0, 1), (-1, 0), (0, -1), (1, 0)] {
        game.move_by(dx, dy);
        copy.move_by(dx, dy);
        assert_eq!(copy.grid, game.grid);
        assert_eq!(copy.avatar, game.avatar);
    }
}

#[test]
fn reject_corrupted_save() {
    assert!(Game::restore("missing world: bad input").is_err());
}
