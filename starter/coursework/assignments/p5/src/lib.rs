use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Pos {
    pub x: usize,
    pub y: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tile {
    Void,
    Wall,
    Floor,
}

impl Tile {
    pub fn glyph(self) -> char {
        match self {
            Self::Void => ' ',
            Self::Wall => '#',
            Self::Floor => '.',
        }
    }
}

/// The lower left is (0, 0). The vector stores one row at a time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grid {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0);
        Self {
            width,
            height,
            tiles: vec![Tile::Void; width * height],
        }
    }
    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }
    pub fn get(&self, p: Pos) -> Option<Tile> {
        if p.x < self.width && p.y < self.height {
            Some(self.tiles[p.y * self.width + p.x])
        } else {
            None
        }
    }
    pub fn set(&mut self, p: Pos, value: Tile) {
        assert!(p.x < self.width && p.y < self.height);
        self.tiles[p.y * self.width + p.x] = value;
    }
}

/// The provided generator produces the same sequence on every supported target.
pub struct Dice(pub u64);
impl Dice {
    pub fn draw(&mut self, limit: usize) -> usize {
        assert!(limit > 0);
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 32) % limit as u64) as usize
    }
}

pub struct Game {
    pub seed: u64,
    pub grid: Grid,
    pub avatar: Pos,
    pub preview: Vec<Pos>,
    pub steps: VecDeque<Pos>,
    pub message: String,
}
impl Game {
    /// Use this practice room to try the controls. Replace it in 5B.
    pub fn generate(seed: u64) -> Self {
        let mut grid = Grid::new(36, 22);
        for y in 4..16 {
            for x in 5..28 {
                let border = y == 4 || y == 15 || x == 5 || x == 27;
                grid.set(Pos { x, y }, if border { Tile::Wall } else { Tile::Floor });
            }
        }
        let mut dice = Dice(seed);
        Self {
            seed,
            grid,
            avatar: Pos {
                x: 7 + dice.draw(16),
                y: 7,
            },
            preview: Vec::new(),
            steps: VecDeque::new(),
            message: "Practice room. Use WASD to test the input adapter.".into(),
        }
    }

    pub fn move_by(&mut self, dx: isize, dy: isize) {
        let (Some(x), Some(y)) = (
            self.avatar.x.checked_add_signed(dx),
            self.avatar.y.checked_add_signed(dy),
        ) else {
            return;
        };
        let destination = Pos { x, y };
        if self.grid.get(destination) == Some(Tile::Floor) {
            self.avatar = destination;
        }
    }

    pub fn click(&mut self, target: Pos) {
        self.message = format!(
            "Selected {}, {}. Implement path preview and movement in 5C.",
            target.x, target.y
        );
    }

    pub fn tick(&mut self) {
        // In 5C, take one step along the chosen path if the move is still legal.
    }

    /// Save enough to resume this game. Include the format version.
    pub fn save(&self) -> Result<String, String> {
        Err("5C: implement the save format".into())
    }
    pub fn restore(_input: &str) -> Result<Self, String> {
        Err("5C: implement the matching reader".into())
    }
}

#[cfg(test)]
mod examples {
    use super::*;
    #[test]
    fn equal_seeds_reproduce_the_initial_scene() {
        let a = Game::generate(42);
        let b = Game::generate(42);
        assert_eq!(a.grid, b.grid);
        assert_eq!(a.avatar, b.avatar);
    }

    #[test]
    fn an_out_of_bounds_position_has_no_tile() {
        assert_eq!(Grid::new(3, 2).get(Pos { x: 0, y: 2 }), None);
    }
}
