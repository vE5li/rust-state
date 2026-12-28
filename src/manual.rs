//! Module providing an extension trait to manually assert that a path is safe.
//!
//! This can be useful for situations where you select an item from a vector or
//! map that you know exists.
//!
//! Example:
//! ```
//! #![feature(auto_traits, negative_impls)]
//! use rust_state::{State, ManuallyAssertExt, RustState, VecItem, VecLookupExt};
//!
//! struct TestItem {
//!     id: u32,
//! }
//!
//! impl VecItem for TestItem {
//!     type Id = u32;
//!
//!     fn get_id(&self) -> Self::Id {
//!         self.id
//!     }
//! }
//!
//! #[derive(RustState)]
//! #[state_root]
//! struct MyState {
//!     items: Vec<TestItem>,
//! }
//!
//! let state = State::new(MyState {
//!     items: vec![TestItem { id: 10 }],
//! });
//!
//! // We *know* that our item exists, so we can wrap the path with `manually_asserted`.
//! let item_path = MyState::path().items().lookup(10).manually_asserted();
//!
//! // We can use `get` since the path is safe.
//! assert_eq!(state.get(&item_path).id, 10);
//! ```

use std::marker::PhantomData;

use crate::{Path, Selector};

struct ManuallyAsserted<State, AssertedPath, To> {
    path: AssertedPath,
    _marker: PhantomData<(fn() -> State, fn() -> To)>,
}

impl<State, AssertedPath, To> Clone for ManuallyAsserted<State, AssertedPath, To>
where
    AssertedPath: Copy,
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<State, AssertedPath, To> Copy for ManuallyAsserted<State, AssertedPath, To> where AssertedPath: Copy {}

impl<'s, State, AssertedPath, To> Selector<'s, State, To> for ManuallyAsserted<State, AssertedPath, To>
where
    State: 's,
    AssertedPath: Path<'s, State, To, false>,
{
    fn select<'a>(&'a self, state: &'a State) -> Option<&'a To>
    where
        's: 'a,
    {
        self.path.select(state)
    }
}

impl<'s, State, AssertedPath, To> Path<'s, State, To> for ManuallyAsserted<State, AssertedPath, To>
where
    State: 's,
    AssertedPath: Path<'s, State, To, false>,
{
    fn follow<'a>(&self, state: &'a State) -> Option<&'a To>
    where
        's: 'a,
    {
        self.path.follow(state)
    }

    fn follow_mut<'a>(&self, state: &'a mut State) -> Option<&'a mut To>
    where
        's: 'a,
    {
        self.path.follow_mut(state)
    }
}

pub trait ManuallyAssertExt<'s, State, To>
where
    State: 's,
    Self: Path<'s, State, To, false>,
{
    fn manually_asserted(self) -> impl Path<'s, State, To> {
        ManuallyAsserted {
            path: self,
            _marker: PhantomData,
        }
    }
}

// Blanket implementation.
impl<'s, State, To, T> ManuallyAssertExt<'s, State, To> for T
where
    State: 's,
    T: Path<'s, State, To, false>,
{
}
