pub mod snapshot;
pub mod state;

#[cfg(test)]
mod tests {
    use crate::snapshot::take_snapshot;
    use crate::state::State;

    #[test]
    fn basic_usage() {
        let state = State::new(1234);
        let snapshot = take_snapshot();

        state.set(1337);

        assert_eq!(*state.get(), 1337);

        snapshot.enter(Box::new(move || {
            assert_eq!(*state.get(), 1234);
        }))
    }
}
