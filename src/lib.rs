#![feature(auto_traits)]
#![feature(negative_impls)]

// Reexport self as `rust_state` so that the derive macro works in this crate.
extern crate self as rust_state;

mod array;
mod as_ref;
mod downcast;
mod manual;
mod map;
mod option;
mod path;
mod state;
mod vec;

pub use array::ArrayLookupExt;
pub use as_ref::AsRefExt;
pub use downcast::DowncastExt;
pub use macros::RustState;
pub use manual::ManuallyAssertExt;
pub use map::{MapItem, MapLookupExt};
pub use option::OptionExt;
pub use path::{AutoImplSelector, Path, PathExt, Selector, SelectorExt};
pub use state::{State, StateMarker, UpdateError};
pub use vec::{VecIndexExt, VecItem, VecLookupExt};

// TODO: Make all of this into test cases
mod foobar {
    use rust_state::{RustState, State};

    use crate::Path;

    fn generic() {
        #[derive(RustState)]
        struct Inner<REE>(REE);

        #[derive(RustState)]
        #[state_root]
        struct MyState<REE>(Inner<REE>);

        let mut state = State::new(MyState(Inner(0_usize)));
        let inner_path = MyState::path()._0()._0();

        state.update_value(inner_path, 10);

        state.apply().unwrap();

        assert_eq!(*state.get(&inner_path), 10);
    }

    fn lifetime() {
        #[derive(RustState)]
        #[state_root]
        struct MyState<'foo>(&'foo ());

        let mut state = State::new(MyState(&()));
        let inner_path = MyState::path()._0();

        state.update_value(inner_path, &());

        state.apply().unwrap();

        assert_eq!(**state.get(&inner_path), ());
    }

    fn both() {
        #[derive(RustState)]
        #[state_root]
        struct MyState<'lifetime, T: 'lifetime> {
            gen: &'lifetime T,
            vector: Vec<MyState<'static, usize>>,
        }

        let _ = State::new(MyState {
            gen: &0,
            vector: vec![MyState {
                gen: &10,
                vector: Vec::new(),
            }],
        });
        let path = MyState::<'_, usize>::path().vector();
    }

    fn static_ease() {
        #[derive(RustState)]
        #[state_root]
        struct MyState {
            value: &'static usize,
        };

        let value_path = MyState::path().value();

        fn uses_path<T: Path<'static, MyState, &'static usize>>(path: T) {
            let _ = path;
        }

        uses_path(value_path);
    }
}
