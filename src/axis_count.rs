use std::num::NonZeroU32;
use thiserror::Error;

/// A count of coordinates along a dimension.
///
/// ## Maximum and Minimum values
///
/// An `AxisCount` cannot be zero because it counts points along a dimension in a region and a region contains at least one point. In contrast, the length **can** be zero as it measures the length between the extremes along a dimension. In general, the maximums and minimums are as follows.
///
/// |                  | Min | Max      |
/// |------------------| --- | ---      |
/// |    AxisCount     |  1  | `u32::MAX` |
/// |    [`AxisLength`](crate::AxisLength)    |   0 | `u32::MAX - 1` |
/// | [`Coordinate`](crate::Coordinate) | `i32::MIN + 1` | `i32::MAX` |
///
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AxisCount(u32);

impl AxisCount {
    pub const MAX: Self = Self(u32::MAX);
    pub const MIN: Self = Self(1);

    #[inline]
    pub const fn as_u32(&self) -> u32 {
        self.0
    }

    pub(crate) fn from_len(length: u32) -> Self {
        debug_assert!(length < u32::MAX);
        Self(length + 1)
    }

    #[cfg(test)]
    pub(crate) fn from_u64_unchecked(count: u64) -> Self {
        assert!(count > 0 && count <= u64::from(u32::MAX));
        let value: u32 = u32::try_from(count).unwrap();
        Self(value)
    }
}

impl std::fmt::Debug for AxisCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_u32().fmt(f)
    }
}

impl PartialEq<u32> for AxisCount {
    fn eq(&self, other: &u32) -> bool {
        self.as_u32() == *other
    }
}

impl PartialOrd<u32> for AxisCount {
    fn partial_cmp(&self, other: &u32) -> Option<std::cmp::Ordering> {
        Some(self.as_u32().cmp(other))
    }
}

impl From<NonZeroU32> for AxisCount {
    fn from(value: NonZeroU32) -> Self {
        let value: u32 = value.into();
        Self(value)
    }
}

impl From<AxisCount> for u64 {
    fn from(value: AxisCount) -> Self {
        value.0.into()
    }
}

macro_rules! try_from_unsigned {
    ($($number_type:ty),+ $(,)?) => {
        $(
            impl TryFrom<$number_type> for AxisCount {
                type Error = AxisCountError;

                fn try_from(count: $number_type) -> Result<Self, Self::Error> {
                    let count = u64::try_from(count).unwrap_or(u64::MAX);
                    if count == 0 {
                        Err(AxisCountError::Zero)
                    } else if count > u64::from(u32::MAX) {
                        Err(AxisCountError::TooLarge(count))
                    } else if count == u64::from(u32::MAX) {
                        Ok(AxisCount::MAX)
                    } else {
                        Ok(AxisCount(u32::try_from(count).expect("bounds already checked")))
                    }
                }
            }
        )+
    };
}

macro_rules! try_from_signed {
    ($($number_type:ty),+ $(,)?) => {
        $(
            impl TryFrom<$number_type> for AxisCount {
                type Error = AxisCountError;

                fn try_from(count: $number_type) -> Result<Self, Self::Error> {
                    if count < 0 {
                        return Err(AxisCountError::Negative(i64::try_from(count).unwrap_or(i64::MIN)));
                    };

                    let count = u64::try_from(count).map_err(|_| AxisCountError::TooLarge(u64::MAX))?;

                    AxisCount::try_from(count)
                }
            }
        )+
    };
}

try_from_unsigned!(u8, u16, u32, usize, u64);
try_from_signed!(i8, i16, i32, isize, i64);

impl std::fmt::Display for AxisCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 == u32::MAX {
            write!(f, "{}", u64::from(u32::MAX))
        } else {
            write!(f, "{}", self.0)
        }
    }
}

impl TryFrom<AxisCount> for u32 {
    type Error = AxisCountError;
    fn try_from(value: AxisCount) -> Result<Self, Self::Error> {
        if value.0 == 0 {
            Err(AxisCountError::Zero)
        } else {
            Ok(value.0)
        }
    }
}

/// An error related to an `AxisCount`.
///
/// # Capacity
///
/// This type is able to represent errors caused by user attempts to create an `AxisCount` from a `count
/// <= u64::MAX`. If `count >u64::MAX`, the error simply reports that the user tried to create an
/// axis `count >= u64::MAX` (rather than the exact value of count, as it otherwise does).
/// This error behaves similarly for negative `counts < i64::MIN`.
///
/// When constructing this error, it is recommended to clamp `counts > u64::MAX` to `u64::MAX` and
/// `counts < i64::MIN`  to `i64::MIN`.
// TRADEOFF: A decision was made to store positive count errors as u64s, even though there might be
// situations where unsigned 128 bit values cause an error, most likely via a usize on a 128-bit target.
//
// The downside is that it makes AxisCountError unable to report the exact
// count value that caused the error for counts > u64::MAX.
//
// The benefit is that AxisCountError can store a u64 instead of a u128 internally, which
// benefits a vast majority of users by making the Error type smaller.
//
// Similarly, it was decided to store negative values as i64s instead of i128s.
// This results in the corresponding behavior for counts < i64::MIN
#[derive(Debug, Error, Clone, PartialEq)]
#[non_exhaustive]
#[error("Axis Count Error")]
pub enum AxisCountError {
    #[error("Tried to create an axis count that was greater than AxisCount::MAX. Count was {}", describe_large_count(*.0))]
    TooLarge(u64),
    #[error("Tried to create a zero axis count")]
    Zero,
    #[error("Tried to create an axis count from a negative number. Count was {}", describe_small_count(*.0))]
    Negative(i64),
}

fn describe_large_count(count: u64) -> String {
    if count == u64::MAX {
        ">= u64::MAX".to_string()
    } else {
        format!("{}", count)
    }
}

fn describe_small_count(count: i64) -> String {
    if count == i64::MIN {
        "<= i64::MIN".to_string()
    } else {
        format!("{}", count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeroes_err() {
        assert_eq!(AxisCount::try_from(0_u8), Err(AxisCountError::Zero));
        assert_eq!(AxisCount::try_from(0_u16), Err(AxisCountError::Zero));
        assert_eq!(AxisCount::try_from(0_u32), Err(AxisCountError::Zero));
        assert_eq!(AxisCount::try_from(0_usize), Err(AxisCountError::Zero));
        assert_eq!(AxisCount::try_from(0_u64), Err(AxisCountError::Zero));
        assert_eq!(AxisCount::try_from(0_i8), Err(AxisCountError::Zero));
        assert_eq!(AxisCount::try_from(0_i16), Err(AxisCountError::Zero));
        assert_eq!(AxisCount::try_from(0_i32), Err(AxisCountError::Zero));
        assert_eq!(AxisCount::try_from(0_isize), Err(AxisCountError::Zero));
        assert_eq!(AxisCount::try_from(0_i64), Err(AxisCountError::Zero));
    }

    #[test]
    fn large_u64_errs() {
        let value: u64 = u32::MAX as u64 + 1;
        assert_eq!(
            AxisCount::try_from(value),
            Err(AxisCountError::TooLarge(value))
        );
    }

    #[test]
    fn axis_count_max_is_ok() {
        assert_eq!(AxisCount::try_from(u32::MAX as u64), Ok(AxisCount::MAX));
    }

    #[test]
    fn i64_max_errs() {
        assert_eq!(
            AxisCount::try_from(i64::MAX),
            Err(AxisCountError::TooLarge(i64::MAX as u64))
        )
    }

    #[test]
    fn negative_errs() {
        assert_eq!(
            AxisCount::try_from(-1_i8),
            Err(AxisCountError::Negative(-1))
        );
        assert_eq!(
            AxisCount::try_from(-1_i16),
            Err(AxisCountError::Negative(-1))
        );
        assert_eq!(
            AxisCount::try_from(-1_i32),
            Err(AxisCountError::Negative(-1))
        );
        assert_eq!(
            AxisCount::try_from(-1_isize),
            Err(AxisCountError::Negative(-1))
        );
        assert_eq!(
            AxisCount::try_from(-1_i64),
            Err(AxisCountError::Negative(-1))
        );
    }
}
