use crate::AbsoluteDirection;
use crate::AxisLength;
use crate::Coordinate;
use crate::Positioned;
use crate::bounded::Bounded;
use crate::bounded::MaybeOriginBounded;
use crate::bounded::MaybeOriginCentered;
use crate::bounded::OriginCenteredness;

/// A bounded region.
#[derive(Debug, Clone, Copy, Hash)]
pub struct Bounds {
    northwest: Coordinate,
    southwest: Coordinate,
    northeast: Coordinate,
    southeast: Coordinate,
}

impl Bounds {
    /// Creates bounds from two boundaries along each axis.
    ///
    /// The boundary arguments may be provided in either order.
    ///
    /// # Panics
    ///
    /// This method panics when any of the provided boundary positions do not fit inside a [`Coordinate`].
    ///
    pub fn from_boundaries(x1: i32, x2: i32, y1: i32, y2: i32) -> Self {
        let x_min = x1.min(x2);
        let x_max = x1.max(x2);
        let y_min = y1.min(y2);
        let y_max = y1.max(y2);

        #[allow(
            clippy::absurd_extreme_comparisons,
            reason = "This check is useful to keep future changes in sync, if Coordinate::MIN or Coordinate::MAX were to change in future."
        )]
        if x_min < Coordinate::MIN
            || x_max > Coordinate::MAX
            || y_min < Coordinate::MIN
            || y_max > Coordinate::MAX
        {
            panic!("Provided coordinates are out of bounds")
        }

        Self {
            northwest: Coordinate { x: x_min, y: y_max },
            southwest: Coordinate { x: x_min, y: y_min },
            northeast: Coordinate { x: x_max, y: y_max },
            southeast: Coordinate { x: x_max, y: y_min },
        }
    }

    pub fn expand_in_direction(&mut self, dir: AbsoluteDirection) {
        for c in self.mut_coordinates_facing_direction(&dir) {
            *c = c.coordinate_in_direction(dir, AxisLength::from(1_u8));
        }
    }

    pub fn add_top_row(&mut self) {
        self.northwest = self
            .northwest
            .coordinate_in_direction(AbsoluteDirection::North, AxisLength::from(1_u8));
        self.northeast = self
            .northeast
            .coordinate_in_direction(AbsoluteDirection::North, AxisLength::from(1_u8));
    }

    pub fn add_bottom_row(&mut self) {
        self.southwest = self
            .southwest
            .coordinate_in_direction(AbsoluteDirection::South, AxisLength::from(1_u8));
        self.southeast = self
            .southeast
            .coordinate_in_direction(AbsoluteDirection::South, AxisLength::from(1_u8));
    }

    fn mut_coordinates_facing_direction(
        &mut self,
        dir: &AbsoluteDirection,
    ) -> [&mut Coordinate; 2] {
        use AbsoluteDirection::*;
        match dir {
            North => [&mut self.northwest, &mut self.northeast],
            South => [&mut self.southeast, &mut self.southwest],
            East => [&mut self.southeast, &mut self.northeast],
            West => [&mut self.northwest, &mut self.southwest],
        }
    }
}

impl<B: Bounded> PartialEq<B> for Bounds {
    fn eq(&self, other: &B) -> bool {
        other.x_min_boundary() == self.x_min_boundary()
            && other.x_max_boundary() == self.x_max_boundary()
            && other.y_max_boundary() == self.y_max_boundary()
            && other.y_min_boundary() == self.y_min_boundary()
    }
}

impl OriginCenteredness for Bounds {
    type Distinguisher = MaybeOriginCentered;
}

impl MaybeOriginBounded for Bounds {
    fn x_min(&self) -> i32 {
        self.southwest.x
    }

    fn x_max(&self) -> i32 {
        self.southeast.x
    }

    fn y_min(&self) -> i32 {
        self.southwest.y
    }

    fn y_max(&self) -> i32 {
        self.northeast.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bounded::test::check_x_count;
    use crate::bounded::test::check_x_len;
    use crate::bounded::test::check_x_max;
    use crate::bounded::test::check_x_min;
    use crate::bounded::test::check_y_count;
    use crate::bounded::test::check_y_len;
    use crate::bounded::test::check_y_max;
    use crate::bounded::test::check_y_min;

    #[test]
    fn new() {
        let bounds = Bounds::from_boundaries(0, 0, 0, 0);
        assert_eq!(bounds.northwest_corner(), Coordinate::default());
        assert_eq!(bounds.southwest_corner(), Coordinate::default());
        assert_eq!(bounds.northeast_corner(), Coordinate::default());
        assert_eq!(bounds.southeast_corner(), Coordinate::default());
        check_x_count(bounds, 1);
        check_y_count(bounds, 1);
    }

    #[test]
    fn from_boundaries_normalizes_boundary_order() {
        let bounds = Bounds::from_boundaries(3, -2, 7, -5);

        check_x_min(bounds, -2);
        check_x_max(bounds, 3);
        check_y_min(bounds, -5);
        check_y_max(bounds, 7);
    }

    #[test]
    fn from_boundaries_accepts_full_coordinate_span() {
        let bounds = Bounds::from_boundaries(
            Coordinate::MIN,
            Coordinate::MAX,
            Coordinate::MAX,
            Coordinate::MIN,
        );

        check_x_min(bounds, Coordinate::MIN);
        check_x_max(bounds, Coordinate::MAX);
        check_y_min(bounds, Coordinate::MIN);
        check_y_max(bounds, Coordinate::MAX);
    }

    #[test]
    fn geometric_x_length_handles_full_coordinate_span() {
        let bounds = Bounds {
            northwest: Coordinate {
                x: Coordinate::MIN,
                y: 0,
            },
            southwest: Coordinate {
                x: Coordinate::MIN,
                y: 0,
            },
            northeast: Coordinate {
                x: Coordinate::MAX,
                y: 0,
            },
            southeast: Coordinate {
                x: Coordinate::MAX,
                y: 0,
            },
        };

        check_x_len(bounds, u32::from(AxisLength::MAX));
    }

    #[test]
    fn geometric_y_length_handles_full_coordinate_span() {
        let bounds = Bounds {
            northwest: Coordinate {
                y: Coordinate::MAX,
                x: 0,
            },
            southwest: Coordinate {
                y: Coordinate::MIN,
                x: 0,
            },
            northeast: Coordinate {
                y: Coordinate::MAX,
                x: 0,
            },
            southeast: Coordinate {
                y: Coordinate::MIN,
                x: 0,
            },
        };
        check_y_len(bounds, u32::from(AxisLength::MAX));
    }

    #[test]
    fn x_coordinate_count_supports_full_coordinate_span() {
        let bounds = Bounds::from_boundaries(Coordinate::MIN, Coordinate::MAX, 0, 0);
        check_x_count(bounds, u32::MAX as u64);
    }

    #[test]
    fn y_coordinate_count_supports_full_coordinate_span() {
        let bounds = Bounds::from_boundaries(0, 0, Coordinate::MIN, Coordinate::MAX);
        check_y_count(bounds, u32::MAX as u64);
    }

    #[test]
    fn max_x_boundary_produces_correct_x_count() {
        let bounds = Bounds::from_boundaries(0, Coordinate::MAX, 0, 0);
        let expected_x_count = u64::try_from(Coordinate::MAX)
            .unwrap()
            .checked_add(1)
            .unwrap();
        check_x_count(bounds, expected_x_count);
    }

    #[test]
    fn max_y_boundary_produces_correct_y_count() {
        let bounds = Bounds::from_boundaries(0, 0, 0, Coordinate::MAX);
        let expected_y_count = u64::try_from(Coordinate::MAX)
            .unwrap()
            .checked_add(1)
            .unwrap();
        check_y_count(bounds, expected_y_count);
    }

    #[test]
    #[should_panic]
    fn max_x_length_with_expansion_panic() {
        let mut bounds = Bounds::from_boundaries(Coordinate::MIN, Coordinate::MAX, 0, 0);
        bounds.expand_in_direction(AbsoluteDirection::East);
    }

    #[test]
    #[should_panic]
    fn max_y_length_with_expansion_panic() {
        let mut bounds = Bounds::from_boundaries(0, 0, Coordinate::MIN, Coordinate::MAX);
        bounds.expand_in_direction(AbsoluteDirection::North);
    }

    #[test]
    fn longest_y_boundary_produces_correct_y_count() {
        let bounds = Bounds::from_boundaries(0, 0, Coordinate::MIN, Coordinate::MAX);
        let expected_y_count = u64::from(Coordinate::MAX.abs_diff(Coordinate::MIN))
            .checked_add(1)
            .unwrap();
        check_y_count(bounds, expected_y_count);
    }

    #[test]
    fn longest_x_boundary_produces_correct_x_count() {
        let bounds = Bounds::from_boundaries(Coordinate::MIN, Coordinate::MAX, 0, 0);
        let expected_x_count = u64::from(Coordinate::MAX.abs_diff(Coordinate::MIN))
            .checked_add(1)
            .unwrap();
        check_x_count(bounds, expected_x_count);
    }

    #[test]
    fn add_row_test() {
        let mut bounds = Bounds::from_boundaries(-10, -9, -10, -8);
        check_y_count(bounds, 3);
        bounds.add_top_row();
        bounds.add_bottom_row();
        check_x_count(bounds, 2);
        check_y_count(bounds, 5);
    }

    #[test]
    fn expansion_test() {
        let mut bounds = Bounds::from_boundaries(0, 0, 0, 0);
        check_y_count(bounds, 1);
        bounds.expand_in_direction(AbsoluteDirection::North);
        check_y_count(bounds, 2);
        bounds.expand_in_direction(AbsoluteDirection::South);
        check_y_count(bounds, 3);

        check_x_count(bounds, 1);
        bounds.expand_in_direction(AbsoluteDirection::East);
        check_x_count(bounds, 2);
    }

    macro_rules! check_to_grid_like {
        ([$nw:expr, $se:expr] with [$x:expr, $y:expr] is out of bounds) => {
            let lengths = [
                AxisLength::try_from($x).unwrap(),
                AxisLength::try_from($y).unwrap(),
            ];
            let bounds = Bounds::from_boundaries($nw.0, $se.0, $nw.1, $se.1);
            assert!(bounds.to_grid_like(lengths).is_err())
        };

        ([$nw:expr, $se:expr] with [$x:expr, $y:expr] has out of bounds pos ($x_err:expr, $y_err:expr)) => {
            let lengths = [
                AxisLength::try_from($x).unwrap(),
                AxisLength::try_from($y).unwrap(),
            ];
            let bounds = Bounds::from_boundaries($nw.0, $se.0, $nw.1, $se.1);
            let res = bounds.to_grid_like(lengths);
            if let Err(bounds_err) = res {
                assert_eq!(bounds_err.position().expect("must have position").x, $x_err);
                assert_eq!(bounds_err.position().expect("must have position").y, $y_err);
            } else {
                panic!("expected out of bounds but wasn't!");
            }
        };
        ([$nw:expr, $se:expr] with [$x:expr, $y:expr] is within bounds) => {
            let lengths = [
                AxisLength::try_from($x).unwrap(),
                AxisLength::try_from($y).unwrap(),
            ];
            let bounds = Bounds::from_boundaries($nw.0, $se.0, $nw.1, $se.1);
            assert!(bounds.to_grid_like(lengths).is_ok())
        };
    }

    #[test]
    fn to_grid_like_out_of_bounds() {
        check_to_grid_like!([(0,0), (0,0)] with [5,5] has out of bounds pos (5,-5));
        check_to_grid_like!([(Coordinate::MIN, Coordinate::MAX), (0, 0)] with [u32::MAX -1,u32::MAX-1] has out of bounds pos (Coordinate::MAX,Coordinate::MIN));
        check_to_grid_like!([(Coordinate::MAX,Coordinate::MIN), (Coordinate::MAX,Coordinate::MIN)] with [0,0] is within bounds);
        check_to_grid_like!([(0,0), (0,0)] with [0,0] is within bounds);
        check_to_grid_like!([(0,0), (0,0)] with [1,1] has out of bounds pos (1, -1));
        check_to_grid_like!([(0,0), (10,-10)] with [5,5] is within bounds);
        check_to_grid_like!([(-5,5), (5, -5)] with [100,0] is out of bounds);
    }

    #[test]
    fn test_to_matrix_like_max_bounds() {
        let bounds = Bounds::from_boundaries(
            Coordinate::MIN,
            Coordinate::MAX,
            Coordinate::MIN,
            Coordinate::MAX,
        );
        let result = bounds.to_matrix_like(&Coordinate {
            x: Coordinate::MAX,
            y: Coordinate::MIN,
        });
        assert_eq!(result[0], AxisLength::MAX);
        assert_eq!(result[1], AxisLength::MAX);
    }
}
