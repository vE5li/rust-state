//! Module providing a trait and an extension trait to index a map in the state.
//!
//! Example:
//! ```
//! #![feature(auto_traits, negative_impls)]
//! use std::collections::HashMap;
//! use rust_state::{State, ManuallyAssertExt, RustState, MapItem, MapLookupExt};
//!
//! #[derive(Debug, PartialEq, Eq)]
//! struct TestItem;
//!
//! impl MapItem for TestItem {
//!     type Id = u32;
//! }
//!
//! #[derive(RustState)]
//! #[state_root]
//! struct MyState {
//!     items: HashMap<u32, TestItem>,
//! }
//!
//! let state = State::new(MyState {
//!     items: HashMap::from([(10, TestItem)]),
//! });
//!
//! let item_path = MyState::path().items().lookup(10);
//!
//! assert_eq!(state.try_get(&item_path), Some(&TestItem));
//! ```

use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;

use crate::{Path, Selector};

pub trait MapItem {
    type Id: Eq + PartialEq + Hash + Copy;
}

struct MapLookup<State, Path, Item, const SAFE: bool>
where
    Item: MapItem,
{
    path: Path,
    id: Item::Id,
    _marker: PhantomData<State>,
}

impl<State, Path, Item, const SAFE: bool> Clone for MapLookup<State, Path, Item, SAFE>
where
    Path: Copy,
    Item: MapItem,
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<State, Path, Item, const SAFE: bool> Copy for MapLookup<State, Path, Item, SAFE>
where
    Path: Copy,
    Item: MapItem,
{
}

impl<'s, State, Path, Item, const SAFE: bool> Selector<'s, State, Item, false> for MapLookup<State, Path, Item, SAFE>
where
    State: 's,
    Path: crate::Path<'s, State, HashMap<Item::Id, Item>, SAFE>,
    Item: MapItem + 's,
{
    fn select<'a>(&'a self, state: &'a State) -> Option<&'a Item>
    where
        's: 'a,
    {
        self.path.follow(state)?.get(&self.id)
    }
}

impl<'s, State, Path, Item, const SAFE: bool> crate::Path<'s, State, Item, false> for MapLookup<State, Path, Item, SAFE>
where
    State: 's,
    Path: crate::Path<'s, State, HashMap<Item::Id, Item>, SAFE>,
    // TODO: Why is this 's bound necessary? I'm not sure how this is getting captured
    Item: MapItem + 's,
{
    fn follow<'a>(&self, state: &'a State) -> Option<&'a Item>
    where
        's: 'a,
    {
        self.path.follow(state)?.get(&self.id)
    }

    fn follow_mut<'a>(&self, state: &'a mut State) -> Option<&'a mut Item>
    where
        's: 'a,
    {
        self.path.follow_mut(state)?.get_mut(&self.id)
    }
}

pub trait MapLookupExt<'s, State, T, Item, const SAFE: bool>
where
    State: 's,
    Self: Path<'s, State, HashMap<Item::Id, Item>, SAFE>,
    Item: MapItem + 's,
{
    fn lookup(self, id: Item::Id) -> impl Path<'s, State, Item, false> {
        MapLookup {
            path: self,
            id,
            _marker: PhantomData,
        }
    }
}

impl<'s, State, T, Item, const SAFE: bool> MapLookupExt<'s, State, T, Item, SAFE> for T
where
    State: 's,
    T: Path<'s, State, HashMap<Item::Id, Item>, SAFE>,
    Item: MapItem + 's,
{
}
