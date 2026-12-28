//! Module providing a trait and implementation to dereference [`AsRef<T>`]
//! paths in the state.
//!
//! This allows paths that resolve to types implementing `AsRef<T>` to be
//! treated as if they point directly to `T`.
//!
//! Example:
//! ```
//! #![feature(auto_traits, negative_impls)]
//! use rust_state::{AsRefExt, State, Path, RustState};
//!
//! #[derive(Debug, PartialEq, Eq)]
//! struct TestItem {
//!     value: u32,
//! }
//!
//! #[derive(RustState)]
//! #[state_root]
//! struct MyState {
//!     inner: Box<TestItem>,
//! }
//!
//! let state = State::new(MyState {
//!     inner: Box::new(TestItem { value: 42 }),
//! });
//!
//! let path = MyState::path().inner().path_as_ref();
//!
//! assert_eq!(state.get(&path), &TestItem { value: 42 });
//! ```

use std::marker::PhantomData;

use crate::{Path, Selector};

/// A path that dereferences a type implementing [`AsRef<T>`] in the state into
/// a path of `T`.
///
/// This type is not accessible outside this module. Instead,
/// [`AsRefExt`] is used to construct it and receive an `impl Path<State, T>`.
struct AsRefPath<State, RefPath, Inner, Target, const SAFE: bool> {
    ref_path: RefPath,
    _marker: PhantomData<(State, Inner, Target)>,
}

impl<State, RefPath, Inner, Target, const SAFE: bool> Clone for AsRefPath<State, RefPath, Inner, Target, SAFE>
where
    RefPath: Copy,
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<State, RefPath, Inner, Target, const SAFE: bool> Copy for AsRefPath<State, RefPath, Inner, Target, SAFE> where RefPath: Copy {}

impl<'s, State, RefPath, Inner, Target, const SAFE: bool> Selector<'s, State, Target, SAFE>
    for AsRefPath<State, RefPath, Inner, Target, SAFE>
where
    State: 's,
    RefPath: Path<'s, State, Inner, SAFE>,
    Inner: AsRef<Target> + 's,
    Target: 's,
{
    fn select<'a>(&'a self, state: &'a State) -> Option<&'a Target>
    where
        's: 'a,
    {
        self.ref_path.follow(state).map(|inner| inner.as_ref())
    }
}

impl<'s, State, RefPath, Inner, Target, const SAFE: bool> Path<'s, State, Target, SAFE> for AsRefPath<State, RefPath, Inner, Target, SAFE>
where
    State: 's,
    RefPath: Path<'s, State, Inner, SAFE>,
    Inner: AsRef<Target> + AsMut<Target> + 's,
    Target: 's,
{
    fn follow<'a>(&self, state: &'a State) -> Option<&'a Target>
    where
        's: 'a,
    {
        self.ref_path.follow(state).map(|inner| inner.as_ref())
    }

    fn follow_mut<'a>(&self, state: &'a mut State) -> Option<&'a mut Target>
    where
        's: 'a,
    {
        self.ref_path.follow_mut(state).map(|inner| inner.as_mut())
    }
}

pub trait AsRefExt<'s, State, Inner, Target, const SAFE: bool>
where
    State: 's,
    Self: Path<'s, State, Inner, SAFE>,
    Inner: AsRef<Target> + AsMut<Target> + 's,
    Target: 's,
{
    fn path_as_ref(self) -> impl Path<'s, State, Target, SAFE> {
        AsRefPath {
            ref_path: self,
            _marker: PhantomData,
        }
    }
}

impl<'s, State, T, Inner, Target, const SAFE: bool> AsRefExt<'s, State, Inner, Target, SAFE> for T
where
    State: 's,
    T: Path<'s, State, Inner, SAFE>,
    Inner: AsRef<Target> + AsMut<Target> + 's,
    Target: 's,
{
}
