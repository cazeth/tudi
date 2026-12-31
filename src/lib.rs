#![warn(missing_debug_implementations)]
#![allow(clippy::must_use_candidate)]
mod axis;
mod axis_count;
mod axis_length;
pub mod bounded;
mod bounded_moving_object;
mod coordinate;
mod direction;
mod dynamically_bounded;
mod grid;
mod mover;
mod moving_object;
mod out_of_bounds_error;
mod positioned;
mod turn_error;
pub use crate::axis::Axis;
pub use crate::axis_count::AxisCount;
pub use crate::axis_count::AxisCountError;
pub use crate::axis_length::AxisLength;
pub use crate::axis_length::AxisLengthError;
#[doc(inline)]
pub use crate::bounded::Bounded;
#[doc(inline)]
pub use crate::bounded::Bounds;
#[doc(inline)]
pub use crate::bounded::OriginCenteredBounds;
pub use crate::bounded_moving_object::BoundedMovingObject;
pub use crate::coordinate::Coordinate;
pub use crate::direction::AbsoluteDirection;
pub use crate::direction::HorizontalDirection;
pub use crate::direction::RelativeDirection;
pub use crate::direction::VerticalDirection;
pub use crate::dynamically_bounded::DynamicallyBounded;
pub use crate::grid::Grid;
pub use crate::grid::GridCreationError;
pub use crate::grid::GridError;
pub use crate::mover::Mover;
pub use crate::moving_object::MovingObject;
pub use crate::out_of_bounds_error::OutOfBoundsError;
pub use crate::positioned::Positioned;
pub use crate::turn_error::TurnError;
