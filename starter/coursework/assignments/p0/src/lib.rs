#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Air,
    Wall,
    Sand,
    Water,
    Plant,
    Flower,
    Fire,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub kind: Material,
    pub life: u8,
}

impl Cell {
    pub fn new(kind: Material) -> Self {
        Self {
            kind,
            life: if kind == Material::Fire { 4 } else { 0 },
        }
    }
}

pub struct World {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    marked: Vec<bool>,
    tick: usize,
}

impl World {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0);
        Self {
            width,
            height,
            cells: vec![Cell::new(Material::Air); width * height],
            marked: vec![false; width * height],
            tick: 0,
        }
    }
    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }
    fn index(&self, x: usize, y: usize) -> usize {
        assert!(x < self.width && y < self.height);
        y * self.width + x
    }
    pub fn cell(&self, x: usize, y: usize) -> Cell {
        self.cells[self.index(x, y)]
    }
    pub fn paint(&mut self, x: usize, y: usize, kind: Material) {
        let i = self.index(x, y);
        self.cells[i] = Cell::new(kind);
    }
    pub fn step(&mut self) {
        self.marked.fill(false);
        for y in (0..self.height).rev() {
            for x in 0..self.width {
                let i = self.index(x, y);
                if !self.marked[i] {
                    self.update(x, y);
                    self.marked[i] = true;
                }
            }
        }
        self.tick += 1;
    }
    /// A successful move must mark the destination as updated.
    pub fn move_into(&mut self, x: usize, y: usize, dx: isize, dy: isize) -> bool {
        let (Some(nx), Some(ny)) = (x.checked_add_signed(dx), y.checked_add_signed(dy)) else {
            return false;
        };
        if nx >= self.width || ny >= self.height {
            return false;
        }
        let (from, to) = (self.index(x, y), self.index(nx, ny));
        // First exercise: permit moves into Air only and preserve the entire Cell.
        let _ = (from, to);
        false
    }
    fn update(&mut self, x: usize, y: usize) {
        // A working baseline for the display. Replace it with move_into in Milestone 1.
        if self.cell(x, y).kind == Material::Sand
            && y + 1 < self.height
            && self.cell(x, y + 1).kind == Material::Air
        {
            let from = self.index(x, y);
            let to = self.index(x, y + 1);
            self.cells.swap(from, to);
            self.marked[to] = true;
        }
    }
    pub fn color(&self, x: usize, y: usize) -> &'static str {
        // Milestone 3: distinguish fresh and fading fire.
        match self.cell(x, y).kind {
            Material::Air => "#15252e",
            Material::Wall => "#7b8991",
            Material::Sand => "#efc66a",
            Material::Water => "#4ca9df",
            Material::Plant => "#68ab78",
            Material::Flower => "#f19ec2",
            Material::Fire => "#f35e38",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baseline_falls_one_row() {
        let mut w = World::new(1, 3);
        w.paint(0, 0, Material::Sand);
        w.step();
        assert_eq!(w.cell(0, 1).kind, Material::Sand);
        assert_eq!(w.cell(0, 2).kind, Material::Air);
    }

    #[test]
    #[ignore = "P0: four-tick fire"]
    fn fire_expires() {
        let mut w = World::new(1, 1);
        w.paint(0, 0, Material::Fire);
        for _ in 0..4 {
            w.step();
        }
        assert_eq!(w.cell(0, 0).kind, Material::Air);
    }
}
