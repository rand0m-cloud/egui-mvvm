use crate::snapshot::{current_snapshot, MutableSnapshot, Snapshot, SnapshotId, ThreadRef};
use std::any::Any;
use std::cell::RefCell;
use std::hash::Hash;
use std::marker::PhantomData;
use std::rc::Rc;

pub trait StateObject: Any {}

fn state_object_ptr<T: StateObject>(s: &T) -> StateObjectPtr {
    StateObjectPtr(s as *const dyn StateObject)
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StateObjectPtr(*const dyn StateObject);

unsafe impl Send for StateObjectPtr {}
unsafe impl Sync for StateObjectPtr {}

#[derive(Debug, Clone)]
pub struct StateRecord {
    value: Rc<dyn Any>,
    snapshot_id: SnapshotId,
    next: Option<Rc<StateRecord>>,
}

#[derive(Debug, Clone)]
pub struct State<T> {
    next_record: RefCell<Rc<StateRecord>>,
    _phantom: PhantomData<Rc<T>>,
}

impl<T: Clone + 'static> State<T> {
    pub fn new(value: impl Into<Rc<T>>) -> Self {
        let snapshot_id = current_snapshot().as_thread_snapshot().unwrap().id();
        let value = value.into();
        let record = StateRecord {
            value,
            snapshot_id,
            next: None,
        };
        Self {
            next_record: RefCell::new(Rc::new(record.into())),
            _phantom: PhantomData,
        }
    }

    pub fn read(&self, snapshot: &dyn Snapshot<ThreadRef>) -> Rc<T> {
        let snapshot_id = snapshot.id();
        let mut current = Some(self.next_record.borrow().clone());
        while let Some(record) = current {
            if record.snapshot_id <= snapshot_id && snapshot.is_invalid_id(snapshot_id) {
                return record.value.clone().downcast().unwrap_or_else(|_| {
                    unreachable!(
                        "we should never get a state record that isn't {}",
                        std::any::type_name::<T>()
                    )
                });
            }
            current = record.next.clone();
        }
        panic!("No valid state for snapshot id {snapshot_id:?}");
    }

    pub fn write(&self, value: impl Into<Rc<T>>, snapshot: &dyn MutableSnapshot<ThreadRef>) {
        let snapshot_id = snapshot.id();
        let value = value.into();

        let new_record = StateRecord {
            value,
            snapshot_id,
            next: Some(self.next_record.borrow().clone()),
        };
        *self.next_record.borrow_mut() = Rc::new(new_record);

        snapshot.record_write(state_object_ptr(self));
    }

    pub fn get(&self) -> Rc<T> {
        self.read(current_snapshot().as_thread_snapshot().unwrap())
    }

    pub fn set(&self, value: impl Into<Rc<T>>) {
        self.write(
            value,
            current_snapshot().as_mutable_thread_snapshot().unwrap(),
        );
    }
}

impl<T: 'static> StateObject for State<T> {}
