//! Which way a flight of stairs runs. The contract does not say (C has no
//! such thing), so the squares about it do: one steps onto a flight from open
//! ground, and it runs to a wall if there is one.

use nethacked_scene::{Pos, Scene};

/// The side a flight is entered from.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Foot {
    South,
    West,
    North,
    East,
}

use Foot::*;

/// How open the square at `(x, y)` is: 0 a wall, 1 unknown, 2 open.
fn open(scene: &Scene, x: i32, y: i32) -> i32 {
    if x < 0 || y < 0 {
        return 0;
    }
    match scene.cell(Pos::new(x as u16, y as u16)) {
        None => 0,
        Some(c) => c.terrain.map_or(1, |t| 2 * i32::from(!t.blocks_sight())),
    }
}

impl Foot {
    /// The foot of the flight on square `(x, y)`: the most open side, and of
    /// two such the one across from a wall; the south one if all are alike.
    pub fn of(scene: &Scene, (x, y): (i32, i32)) -> Foot {
        let s = open(scene, x, y + 1);
        let w = open(scene, x - 1, y);
        let n = open(scene, x, y - 1);
        let e = open(scene, x + 1, y);
        let mut best = (South, 3 * s - n);
        for (foot, score) in [(West, 3 * w - e), (North, 3 * n - s), (East, 3 * e - w)] {
            if score > best.1 {
                best = (foot, score);
            }
        }
        best.0
    }

    /// Whether one could stand beyond the upper end of the flight on `(x, y)`.
    pub fn open_beyond(self, scene: &Scene, (x, y): (i32, i32)) -> bool {
        let (dx, dy) = match self {
            South => (0, -1),
            West => (1, 0),
            North => (0, 1),
            East => (-1, 0),
        };
        open(scene, x + dx, y + dy) == 2
    }

    /// A direction on the map as a flight sees it that runs north.
    pub fn ray(self, (x, y): (f32, f32)) -> (f32, f32) {
        match self {
            South => (x, y),
            West => (y, -x),
            North => (-x, -y),
            East => (-y, x),
        }
    }

    /// The same of a point, in parts of the square.
    pub fn point(self, (x, y): (f32, f32)) -> (f32, f32) {
        let (x, y) = self.ray((x - 0.5, y - 0.5));
        (x + 0.5, y + 0.5)
    }

    /// Whether the flight lies along the map's rows.
    pub fn across(self) -> bool {
        matches!(self, West | East)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketch;

    fn foot(map: &str) -> Foot {
        let at = map.lines().enumerate().find_map(|(y, l)| {
            let x = l.find(['<', '>'])?;
            Some((x as i32, y as i32))
        });
        let sc = sketch::parse(&format!("map\n{map}\nend\nhero 1 1\n")).unwrap();
        Foot::of(&sc, at.unwrap())
    }

    #[test]
    fn a_flight_by_a_wall_runs_to_that_wall() {
        assert_eq!(foot("#####\n#.<.#\n#...#\n#...#\n#####"), South);
        assert_eq!(foot("#####\n#...#\n#...#\n#.>.#\n#####"), North);
        assert_eq!(foot("#####\n#...#\n#..<#\n#...#\n#####"), West);
        assert_eq!(foot("#####\n#...#\n#>..#\n#...#\n#####"), East);
    }

    #[test]
    fn a_flight_in_the_open_runs_north() {
        assert_eq!(foot("#####\n#...#\n#.<.#\n#...#\n#####"), South);
    }

    #[test]
    fn a_foot_is_never_at_a_wall_while_a_side_is_open() {
        for bits in 1..16 {
            let c = |i: i32| if bits >> i & 1 == 1 { '.' } else { '#' };
            let map = format!(
                "#######\n#.#####\n###{}###\n##{}>{}##\n###{}###\n#######",
                c(0),
                c(1),
                c(2),
                c(3)
            );
            let open = match foot(&map) {
                North => c(0),
                West => c(1),
                East => c(2),
                South => c(3),
            };
            assert_eq!(open, '.', "{map}");
        }
    }

    #[test]
    fn known_ground_is_a_better_foot_than_the_unknown() {
        assert_eq!(foot("#####\n#.,,#\n# > #\n#   #\n#####"), North);
    }

    #[test]
    fn the_foot_turns_to_the_south_of_a_flight_that_runs_north() {
        for (foot, p) in [
            (South, (0.5, 1.0)),
            (West, (0.0, 0.5)),
            (North, (0.5, 0.0)),
            (East, (1.0, 0.5)),
        ] {
            assert_eq!(foot.point(p), (0.5, 1.0), "{foot:?}");
        }
    }
}
