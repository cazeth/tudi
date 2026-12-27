## [0.4.2] - 2026-12-27

### Bug Fixes

- *(bounds)* Update from_boundaries to check min and max
- *(axis-count-error)* Fix handling of counts >= u64::MAX, <= i64::MIN
- *(axis-count)* Change try_from_unsigned! to support better errors

### Refactor

- *(positioned)* Misc refactor to satisfy pedantic clippy
- *(out-of-bounds-error)* Clippy changes
- *(origin-centered-bounds)* Refactor fn new
- *(out-of-bounds-error)* Remove dbg statement
- *(axis-count)* Refactor try_from_signed!
- *(axis-count)* Replace as with .into()
- *(bounds)* Rename function argument for fn from_boundaries
- *(bounded-moving-object)* Rename function arguments for fn new
- *(axis-count)* Replace as with from
- *(axis-count)* Change string formatting for clippy
- *(bounds)* Use Bounds::from_boundaries for construction in tests
- *(grid)* Simplify match arm
- *(min-max)* Derive Clone & Copy for internal enum MinMax
- *(grid)* Merge identical match arms in test helper
- *(clone-grid)* Remove unnecessary semicolons
- *(generic-grid)* Remove unnecessary semicolons
- *(grid-iter)* Remove unnecessary semicolon

### Documentation

- Fix typo in CHANGELOG
- *(positioned)* Misc doc improvements and additions
- *(turn-error)* Fix typo
- *(axis-count-error)* Add docs
- *(origin-centered-bounds)* Fix overview docs
- *(Bounds)* Document Bounds::expand_in_direction
- *(bounded)* Fix doc backticks
- *(bounded-moving-object)* Fix doc backticks
- *(coordinate)* Fix doc backticks
- *(bounded-moving-object)* Fix doc backticks in tests
- Add breaking change notation to CHANGELOG

### Testing

- *(bounds)* Fix test bounds to use Coordinate::MIN/MAX instead of i32::MIN/MAX
- *(bounds)* Add unit tests for panic for Bounds::expand_in_direction

## [0.4.1] - 2026-11-09

### Features

- *(axis-count)* Add From<AxisCount> for u64
- *(grid)* Derive clone
- *(axis)* Create axis as pub type
- *(Coordinate)* Add const Coordinate::MAX and const Coordinate::MIN
- [**breaking**] Replace u32 with AxisLength as function arguments in Positioned::coordinate_in_direction and BoundedMovingObject::move_in_current_direction
- *(out-of-bounds-error)* Add method with_single_direction
- *(out-of-bounds-error)* Add method add_second_direction
- *(grid)* [**breaking**] Remove new
- *(bounded-moving-object)* [**breaking**] Rename move_in_current_direction_and_return_new_pos
- *(grid)* [**breaking**] Remove print_properties
- *(grid)* [**breaking**] Rename iter_new to iter
- *(grid)* [**breaking**] Rename iter_mut_new to iter_mut
- *(grid)* [**breaking**] Rename iter_mut_elements_new to iter_mut_elements
- *(grid)* [**breaking**] Rename iter_elements_new to iter_elements
- *(AxisCount)* [**breaking**] Change PartialEq and PartialOrd impls
- *(Bounded)* [**breaking**] Return AxisLength for geometric lengths
- *(AxisCount)* [**breaking**] Remove method as_u64
- *(grid)* [**breaking**] Rename transpose_new
- *(grid)* [**breaking**] Rename get_mut_element
- *(dynamically-bounded)* [**breaking**] Change trait error type
- *(bounded-moving-object)* [**breaking**] Change error return type for fn turn_toward
- *(bounded-moving-object)* [**breaking**] Return turn direction by value in turn_toward
- *(bounded-moving-object)* [**breaking**] Rename fn get_signed_boundary_in_direction
- *(Bounds)* [**breaking**] Remove deprecated fn new
- *(coordinate)* [**breaking**] Remove move_in_direction
- *(moving_object)* [**breaking**] Replace u32 with AxisLength for move_in_current_direction
- *(coordinate)* [**breaking**] Remove Coordinate::coordinate_in_direction
- *(moving-object)* [**breaking**] Remove fn get_sum_of_coordinates
- *(out-of-bounds-error)* [**breaking**] Change fn position to return Option<Coordinate>
- *(bounded)* [**breaking**] Replace u32 with AxisLength in fn to_grid_like
- *(bounded)* [**breaking**] Change return type in to_matrix_like
- *(positioned)* [**breaking**] Update fn manhattan_distance_to
- *(positioned)* [**breaking**] Change fn manhattan_distance_to_origin
- *(positioned)* [**breaking**] Change fn signature of fn on_opposite_sides_of_row
- *(positioned)* [**breaking**] Change fn signature in fn on_opposite_sides_of_column
- *(positioned)* [**breaking**] Change fn signature of fn direction_toward
- *(positioned)* [**breaking**] Change fn signature of fn difference

### Bug Fixes

- *(out-of-bounds-error)* Fix fn position

### Refactor

- Replace AxisCount::as_u64 with u64::from
- *(grid-coordinate)* Remove unnecessary Clone trait bound
- *(axis-count)* Redo impl Debug
- *(axis-count)* Refactor x_min and x_max in bounded
- *(origin-centered-bounds)* Replace as_u64 with as_u32
- *(grid)* Remove cross.txt and edges_only.txt imports for tests
- Remove printlns in tests
- *(bounded)* Make filter more concise
- *(grid)* Simplify Tryfrom<Vec<Vec<T>>>
- *(grid)* Rename test fn symmetric_shape_should_transpose_to_itself
- *(moving-object)* Refactor unit tests
- *(bounded)* Replace i32::MIN/MAX with Coordinate::MIN/MAX
- *(grid)* Replace variable count with n inside test helper function
- *(bounded)* Add test method check_ok_coordinate_to_index
- *(out-of-bounds-error)* Refactor error message into a separate method
- *(bounded)* Simplify fn index_to_coordinate
- *(out-of-bounds-error)* Use i128 internally for x- and y-position
- *(bounded)* Add comment
- *(bounds)* Clean up use statements
- *(bounded)* Rework fn to_grid_like
- *(bounded)* Replace generic parameter T with C for consistency
- *(positioned)* Rename cord with coord

### Documentation

- *(bounded-moving-object)* Add docs for fn turn_toward
- *(bounded-moving-object)* Add docs for fn turn
- *(bounded-moving-object)* Add docs for fn move_in_current_direction
- *(AxisCount)* Add intradoc links
- *(moving_object)* Document movement panics
- *(Positioned)* Document movement panics
- *(out-of-bounds-error)* Add overview docs
- *(Positioned)* Improve docs for Positioned::coordinate_in_direction
- *(bounded)* Improve docs for Bounded::coordinate_to_index
- *(bounded)* Fix doc typo in Bounded::x/y_geometric_len
- *(bounded)* Improve docs of fn index_to_coordinate
- *(grid)* Add docs to test helper method empty_grid
- *(out-of-bounds-error)* Add docs to fn new
- *(out-of-bounds-error)* Create docs for fn position
- *(out-of-bounds-error)* Fix overview docs
- *(bounded)* Improve docs

### Testing

- *(grid)* Remove unit tests with imports
- *(grid)* Add double transpose test
- *(grid)* Fix assert_centered_around_origin
- *(coordinate)* Replace move_in_direction with coordinate_in_direction
- *(grid)* Add unit tests for empty_rows
- *(grid)* Add unit tests for fn coordinate_to_index
- *(out-of-bounds-error)* Add unit tests
- *(grid)* Add unit tests for fn index_to_coordinate
- *(bounds)* Remove unit test for invalid out-of-bounds error behavior.
- *(bounds)* Add to_matrix_like unit test
- *(coordinate)* Add unit test for fn manhattan_distance_to_origin

## [0.3.2] - 2026-08-30

### Features

- *(axis_count)* Add const as_u32
- *(AxisLength)* Create

### Bug Fixes

- *(bounded)* Bug
- *(bounded)* Fix to_grid_like

### Other

- *(refactor)* Remove expect clippy lints

### Refactor

- *(bounded-moving-object)* Change test helper fn changing_bounds::set
- Add global warn(missing_debug_implementation)
- *(bounded)* Fix clippy
- Allow must use candidate globally
- *(bounded-moving-object)* Simplify calls
- *(origin-centered-bounds)* Replace is_multiple_of
- *(grid)* Simplify test
- *(bounded)* Replace is_multiple_of
- *(origin-centered-bounded)* Replace use of is_multiple_of
- *(grid)* Remove let chain

### Documentation

- *(grid)* Add docs to move_elements_above/below_in_direction
- *(bounded-moving-object)* Fix docs
- *(grid)* Update docs for fn element

### Testing

- *(bounds)* Add unit tests for fn to_grid_like
- *(bounded-moving-object)* Add and refactor unit tests

### Miscellaneous Tasks

- *(clippy)* Allow Rust 1.85 compatibility lints
- Declare Rust 1.85 MSRV
- Add CI

## [0.3.1] - 2026-08-16

### Bug Fixes

- *(grid)* Return out of bounds error in get_mut_element instead of panicking
- *(grid)* Fix row_filter_move_elements_in_direction
- *(bounded-moving-object)* Fix typo in error message

### Refactor

- *(coordinate)* Refactor method move_in_direction
- *(grid)* Fix typo in unit test name
- *(element)* Simplify
- *(coordinate)* Refactor fn difference

### Documentation

- Fix typos
- *(grid)* Add docs for get_mut_element
- *(bounded)* Update docs out_of_bounds_direction

### Testing

- *(grid)* Add unit tests for get_mut_element
- *(grid)* Add unit tests for move_elements_above_row

## [0.3.0] - 2026-08-13

### 🚀 Features

- *(Grid)* Create fn with_count
- *(grid)* [**breaking**] Make Grid::from_bounds fallible
- *(grid)* Deprecate Grid::new
- *(grid)* Deprecate fn print_properties
- *(grid)* Add construction macro
- *(positioned)* [**breaking**] Change return type of direction_toward
- Misc derive trait implementations
- *(Bounded)* Add out-of-bounds directions
- *(direction)* Implement Display for direction enums
- *(Coordinate)* Implement Display and arithmetic traits
- *(GridError)* Include out-of-bounds directions
- *(Bounds)* Add infallible constructor Bounds::from_boundaries
- *(axis-count)* Add axis count type
- *(bounds)* Deprecate legacy constructor
- *(bounded-moving-object)* Derive Copy
- *(Direction)* Create Vertical and HorizontalDirection
- *(GridCreationError)* [**breaking**] Improve GridCreationError
- *(grid)* [**breaking**] Validate bounds and return VerticalDirection in expand_at_row
- [**breaking**] Replace usize with AxisCount in constructors
- *(bounded)* [**breaking**] Change x/y-count to return AxisCount
- *(bounded)* [**breaking**] Change x/y-geometric_len to return u32
- *(bounded)* [**breaking**] Redo coordinate_to_index to return a u64
- *(bounded)* [**breaking**] Update to_matrix_like to return u32
- *(bounded)* [**breaking**] Change to_grid_like to have argument u32 instead of usize
- *(bounded)* [**breaking**] Change index_to_coordinate to accept u64

### 🐛 Bug Fixes

- *(Grid)* [**breaking**] Handle empty str argument case in fn from_str_by_map
- *(grid)* [**breaking**] Handle empty case in TryFrom<Vec<Vec<Option>>>
- *(bounded-moving-object)* Normalize constructor boundaries
- *(bounded-moving-object)* Preserve boundaries when resizing

### 🚜 Refactor

- *(Grid)* Refactor tests
- *(OriginCenteredBounds)* Fix clippy
- *(Grid)* Refactor fn add_row
- *(Grid)* Remove unnecessary #[allow(unused)]
- *(Grid)* Tidy imports
- *(Grid)* Refactor constructor in test
- *(Grid)* Clippy code fix
- *(Positioned)* Fix comment typos
- *(Grid)* Rename tests to clearer names
- *(grid)* Fix compiler warnings
- *(BoundedMovingObject)* Drop Grid dependency from unit tests
- *(grid)* Refactor unit tests to use helper constructor functions
- *(Grid)* Simplify use declarations in module
- *(grid)* Drop redundant unit tests
- *(bounded)* Use is_multiple_of for boundary calculations
- *(grid)* Remove commented printlns! in fn empty_columns
- *(grid)* Simplify transpose iteration
- *(grid)* Replace T: Coordinate with T: () in unit tests
- *(grid)* Use checked storage helper in unit test
- *(test)* Satisfy clippy collapsible_if
- *(grid)* Document infallible transpose operations
- *(grid)* Refactor iter_mut_elements_new, iter_mut_new and iter_elements_new
- *(BoundedMovingObject)* Remove unnecessary #[allow(deprecated)] in BoundedMovingObject
- *(Coordinate)* Implement Add in terms of AddAssign
- *(BoundedMovingObject)* Rustfmt
- *(grid)* Switch from using Bounds::new to Bounds::from_boundaries
- Rustfmt
- *(bounded-moving-object)* Simplify initialization
- *(bounded-moving-object)* Correct inaccurate southeast corner wording
- *(origin-centered-bounds)* Construct from boundaries
- *(bounded)* Remove commented code
- *(grid)* Simplify fn from_bounds
- *(grid)* Allocate vec once upfront in fn with_count
- *(origin-centered-bounds)* Refactor Self::new
- *(origin-centered-bounds)* Improve impl TryFrom<Bounds>
- Use check_x/y_count in tests

### 📚 Documentation

- *(Bounds)* Improve docs
- *(Grid)* Improve docs
- *(Grid)* Improve docs
- *(Grid)* Add docs
- *(Bounded)* Improve docs
- *(Positioned)* Improve docs
- *(Bounded)* Improve docs
- *(Direction)* Typos
- *(Grid)* Add overview docs
- *(bounded)* Remove grid from doc tests
- *(grid)* Misc improvements
- *(grid)* Replace fn new with with_count in examples
- *(grid)* Link GridError documentation to Grid
- *(grid)* Document test helper panics
- *(bounded)* Clarify border-check documentation
- *(OriginCenteredBounds)* Language improvement
- *(bounded-moving-object)* Remove redundant constructor example
- *(grid)* Update construction to use macro
- *(grid)* Simplify doc examples
- *(grid)* Remove outdated documentation
- *(grid)* Update documentation for with_count
- *(grid)* Add capacity to overview
- *(grid)* Update documentation for fn remove_element
- *(bounded)* Update docs for fn index_to_coordinate
- *(grid)* Add ticks to TryFrom<Vec<Vec<Option<T>>> docs

### 🧪 Testing

- *(Grid)* Add test fn char_not_in_map
- *(grid)* Add x/y count unit tests
- *(grid)* Add unit tests for is_within_bounds
- *(grid)* Fix test bug
- *(grid)* Improve error unit test
- *(grid)* Verify coordinate coverage invariants
- *(grid)* Cover invalid store operations
- *(grid)* Cover Grid::from_bounds
- *(OriginCenteredBounds)* Add unit test for smallest OriginCenteredBounds
- *(OriginCenteredBounds)* Add tests on create from bounds
- *(GridError)* Verify out-of-bounds directions
- *(bounded)* Share boundary assertions
- *(origin-centered-bounds)* Use boundary constructor
- Centralize count assertions
- *(origin-centered-bounds)* Improve unit test
- *(origin-centered-bounds)* Add unit test
- *(grid)* Add geometric len unit tests to Grid
- *(bounds)* Add unit tests for large and small values
- *(origin-centered-bounds)* Add unit tests

## [0.2.0] - 2025-12-18

### 🚀 Features

- [**breaking**] Change usize to u32 in signatures for multiple methods
- *(Bounded)* Add provided method bounded_neighbors_to
- *(Grid)* [**breaking**] Replace fn print_element_status with element_status
- *(Grid)* [**breaking**] Replace from_str_to_unwrapped_with_borrowed_map with from_str_by_map

### 🚜 Refactor

- *(BoundedMovingObject)* Rename internal fn get_bounded_neighbors

### 📚 Documentation

- *(OriginCenteredBounds)* Improve docs
- *(Grid)* Misc improvements
- *(Bounded)* Fix incorrect documentation for fn bounded_neighbors

### 🧪 Testing

- *(Grid)* Refactor check_x_count and check_y_count
- *(Grid)* Add tests for fn check_bounded_to

### ⚙️ Miscellaneous Tasks

- Update version
## [0.1.0] - 2025-10-25

### 🚀 Features

- *(OutofBoundsError)* Derive Clone
- *(GridError)* Derive Clone

### 🐛 Bug Fixes

- *(Grid)* Change the error variant returned in case of out of bounds move

### 🚜 Refactor

- *(Positioned)* Allow clippy::enum_glob_use

### 📚 Documentation

- *(OriginCenteredBounds)* Update docs
- *(Positioned)* Fix docs

### 🧪 Testing

- *(Grid)* Refactor tests
- *(Grid)* Improve test grid constructor function
- *(Grid)* Add tests for method move_elements_in_direction

### ⚙️ Miscellaneous Tasks

- Update Cargo.toml
