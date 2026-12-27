use crate::Positioned;
use std::fmt;
use std::ops::Add;
use std::ops::AddAssign;
use std::ops::Mul;
use std::ops::MulAssign;
use std::ops::Neg;
use std::ops::Sub;
use std::ops::SubAssign;

/// A two-dimensional point.
#[derive(Debug, PartialEq, Eq, Copy, Clone, Default, Hash)]
pub struct Coordinate {
    pub x: i32,
    pub y: i32,
}

impl fmt::Display for Coordinate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({}, {})", self.x, self.y)
    }
}

impl Coordinate {
    /// The largest allowed value along an axis.
    pub const MAX: i32 = i32::MAX;

    /// The smallest allowed value along an axis.
    ///
    /// This value is `i32::MIN + 1`
    pub const MIN: i32 = i32::MIN + 1;

    /// Checks if the coordinate is above a row. If the coordinate is on the row the function returns true.
    pub fn is_above_row(&self, row: i32) -> bool {
        self.y_coordinate() >= row
    }

    /// Checks if the coordinate is below a row. If the coordinate is on the row the function returns true.
    pub fn is_below_row(&self, row: i32) -> bool {
        self.y_coordinate() <= row
    }
}

impl Add for Coordinate {
    type Output = Self;
    fn add(mut self, other: Self) -> Self {
        self += other;
        self
    }
}

impl Positioned for Coordinate {
    fn position(&self) -> &Coordinate {
        self
    }
}

impl AddAssign for Coordinate {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl Mul<i32> for Coordinate {
    type Output = Self;

    fn mul(mut self, scalar: i32) -> Self {
        self *= scalar;
        self
    }
}

impl MulAssign<i32> for Coordinate {
    fn mul_assign(&mut self, scalar: i32) {
        self.x *= scalar;
        self.y *= scalar;
    }
}

impl Neg for Coordinate {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl Sub for Coordinate {
    type Output = Self;
    fn sub(mut self, other: Self) -> Self {
        self -= other;
        self
    }
}

impl SubAssign for Coordinate {
    fn sub_assign(&mut self, other: Self) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::AbsoluteDirection;
    use crate::AxisLength;

    #[test]
    fn display() {
        assert_eq!(Coordinate { x: 3, y: -2 }.to_string(), "(3, -2)");
    }

    #[test]
    pub fn simple_manhattan_distance() {
        assert_eq!(Coordinate { x: 5, y: 5 }.manhattan_distance_to_origin(), 10);
        assert_eq!(
            Coordinate { x: 5, y: -5 }.manhattan_distance_to_origin(),
            10
        );
        assert_eq!(
            Coordinate { x: -5, y: 5 }.manhattan_distance_to_origin(),
            10
        );
        assert_eq!(
            Coordinate { x: -5, y: -5 }.manhattan_distance_to_origin(),
            10
        );
    }

    #[test]
    pub fn test_move() {
        let coordinate = Coordinate { x: 10, y: 10 };
        let new =
            coordinate.coordinate_in_direction(AbsoluteDirection::North, AxisLength::from(1_u8));
        assert_eq!(new, Coordinate { x: 10, y: 11 });
        let new = new.coordinate_in_direction(AbsoluteDirection::South, AxisLength::from(1_u8));
        assert_eq!(new, Coordinate { x: 10, y: 10 });
        let new = new.coordinate_in_direction(AbsoluteDirection::South, AxisLength::from(10_u8));
        assert_eq!(new, Coordinate { x: 10, y: 0 });
        let new = new.coordinate_in_direction(AbsoluteDirection::West, AxisLength::from(10_u8));
        assert_eq!(new, Coordinate { x: 0, y: 0 });
    }

    #[test]
    pub fn add_and_manhattan_distance() {
        assert_eq!(
            (Coordinate { x: 5, y: 5 } + Coordinate { x: 1, y: 0 }).manhattan_distance_to_origin(),
            11
        );
    }

    #[test]
    fn add_assign_coordinates() {
        let mut coordinate = Coordinate { x: 5, y: -2 };
        coordinate += Coordinate { x: 3, y: 4 };
        assert_eq!(coordinate, Coordinate { x: 8, y: 2 });
    }

    #[test]
    fn multiply_coordinate_by_scalar() {
        assert_eq!(Coordinate { x: 5, y: -2 } * 3, Coordinate { x: 15, y: -6 });
    }

    #[test]
    fn multiply_assign_coordinate_by_scalar() {
        let mut coordinate = Coordinate { x: 5, y: -2 };
        coordinate *= 3;
        assert_eq!(coordinate, Coordinate { x: 15, y: -6 });
    }

    #[test]
    fn negate_coordinate() {
        assert_eq!(-Coordinate { x: 5, y: -2 }, Coordinate { x: -5, y: 2 });
    }

    #[test]
    fn subtract_coordinates() {
        assert_eq!(
            Coordinate { x: 5, y: -2 } - Coordinate { x: 3, y: 4 },
            Coordinate { x: 2, y: -6 }
        );
    }

    #[test]
    fn sub_assign_coordinates() {
        let mut coordinate = Coordinate { x: 5, y: -2 };
        coordinate -= Coordinate { x: 3, y: 4 };
        assert_eq!(coordinate, Coordinate { x: 2, y: -6 });
    }

    #[test]
    pub fn manhattan_neighbors() {
        let neighbors = Coordinate::default().manhattan_neighbors();
        assert_eq!(neighbors.len(), 4);
        for direction in [
            AbsoluteDirection::North,
            AbsoluteDirection::South,
            AbsoluteDirection::West,
            AbsoluteDirection::East,
        ] {
            assert!(neighbors.contains(
                &Coordinate::default().coordinate_in_direction(direction, AxisLength::from(1_u8))
            ));
        }
    }

    #[test]
    pub fn manhattan_neighbors_distance() {
        for x in -100..100 {
            for y in -100..100 {
                let main_coordinate = Coordinate { x, y };
                let neighbors = main_coordinate.manhattan_neighbors();
                assert!(neighbors.iter().all(|x| {
                    x.manhattan_distance_to_origin()
                        .abs_diff(main_coordinate.manhattan_distance_to_origin())
                        == 1
                }))
            }
        }
    }

    #[test]
    pub fn manhattan_distance_max_test() {
        let first = Coordinate {
            x: Coordinate::MIN,
            y: Coordinate::MAX,
        };
        let second = Coordinate {
            x: Coordinate::MAX,
            y: Coordinate::MIN,
        };
        let distance = first.manhattan_distance_to(&second);
        assert_eq!(
            distance,
            u64::from(AxisLength::MAX) + u64::from(AxisLength::MAX)
        );
    }

    #[test]
    pub fn should_be_above_row() {
        let c = Coordinate::default();
        assert!(c.is_above_row(-2));
        assert!(c.is_above_row(0));
        assert!(!c.is_above_row(1));
    }

    #[test]
    pub fn should_be_below_row() {
        let c = Coordinate::default();
        assert!(!c.is_below_row(-2));
        assert!(c.is_below_row(0));
        assert!(c.is_below_row(1));
    }
}
