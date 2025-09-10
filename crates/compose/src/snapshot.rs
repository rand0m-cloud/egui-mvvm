use crate::snapshot::sealed::Sealed;
use crate::state::{StateObject, StateObjectPtr};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd, Debug)]
pub struct SnapshotId(pub usize);

impl SnapshotId {
    pub const INVALID: SnapshotId = SnapshotId(0);
    pub const CREATED: SnapshotId = SnapshotId(1);
}

pub type ObserverFn = Rc<dyn Fn(Rc<dyn StateObject>) -> bool>;

#[derive(Debug, thiserror::Error)]
pub enum SnapshotApplyError {
    #[error("conflicting writes to state objects")]
    ConflictingWrites,
}

mod sealed {
    use std::rc::Rc;
    use std::sync::Arc;

    pub trait Sealed {}
    impl<T: Sealed> Sealed for Rc<T> {}
    impl<T: Sealed> Sealed for Arc<T> {}
    impl<T: Sealed> Sealed for Box<T> {}
}

pub trait SnapshotRefType: Sized + 'static {
    type SnapshotRef: Clone;
    type MutableSnapshotRef: Clone;

    fn snapshot_ref<T: Snapshot<Self> + 'static>(t: impl Into<Box<T>>) -> Self::SnapshotRef;
    fn mutable_snapshot_ref<T: MutableSnapshot<Self> + 'static>(
        t: impl Into<Box<T>>,
    ) -> Self::MutableSnapshotRef;
}

pub type SnapshotRef<T> = <T as SnapshotRefType>::SnapshotRef;
pub type MutableSnapshotRef<T> = <T as SnapshotRefType>::MutableSnapshotRef;

pub struct ThreadRef;
impl SnapshotRefType for ThreadRef {
    type SnapshotRef = threaded::SnapshotRef;
    type MutableSnapshotRef = threaded::MutableSnapshotRef;

    fn snapshot_ref<T: Snapshot<Self> + 'static>(t: impl Into<Box<T>>) -> Self::SnapshotRef {
        threaded::SnapshotRef(Rc::new(t.into()))
    }

    fn mutable_snapshot_ref<T: MutableSnapshot<Self>>(
        t: impl Into<Box<T>>,
    ) -> Self::MutableSnapshotRef {
        todo!()
    }
}

pub struct SyncRef;
impl SnapshotRefType for SyncRef {
    type SnapshotRef = Arc<Box<dyn Snapshot<SyncRef>>>;
    type MutableSnapshotRef = Arc<Box<dyn MutableSnapshot<SyncRef>>>;

    fn snapshot_ref<T: Snapshot<Self>>(t: impl Into<Box<T>>) -> Self::SnapshotRef {
        todo!()
    }

    fn mutable_snapshot_ref<T: MutableSnapshot<Self>>(
        t: impl Into<Box<T>>,
    ) -> Self::MutableSnapshotRef {
        todo!()
    }
}

pub trait Snapshot<Ref: SnapshotRefType>: Sealed {
    fn parent(&self) -> Option<Ref::SnapshotRef>;
    fn id(&self) -> SnapshotId;
    fn is_invalid_id(&self, snapshot_id: SnapshotId) -> bool;
    fn take_snapshot(&self, this: SnapshotRef<Ref>) -> SnapshotRef<Ref>;
    fn enter(&self, block: Box<dyn FnOnce()>);
}

pub trait MutableSnapshot<Ref: SnapshotRefType>: sealed::Sealed + Snapshot<Ref> {
    fn parent_mutable(&self) -> Option<Ref::SnapshotRef>;
    fn apply(&self) -> Result<(), SnapshotApplyError>;
    fn record_write(&self, obj: StateObjectPtr);
    fn advance(&self);
    fn modified(&self) -> BTreeSet<StateObjectPtr>;
    fn with_modified(&self, block: Box<dyn FnOnce(&mut BTreeSet<StateObjectPtr>)>);
    fn take_mutable_snapshot(&self) -> MutableSnapshotRef<Ref>;
}

impl<Ref: SnapshotRefType> AsRef<Box<dyn Snapshot<Ref>>> for Box<dyn MutableSnapshot<Ref>> {
    fn as_ref(&self) -> &Box<dyn Snapshot<Ref>> {
        self as &Box<dyn Snapshot<Ref>>
    }
}

pub mod threaded {
    use crate::snapshot::{MutableSnapshot, Snapshot, ThreadRef};
    use std::ops::Deref;
    use std::rc::Rc;

    #[derive(Clone)]
    pub struct SnapshotRef(pub Rc<Box<dyn Snapshot<ThreadRef>>>);

    impl SnapshotRef {
        pub fn new<T: Snapshot<ThreadRef> + 'static>(snapshot: T) -> SnapshotRef {
            SnapshotRef(Rc::new(Box::new(snapshot)))
        }
    }

    #[derive(Clone)]
    pub struct MutableSnapshotRef(pub Rc<Box<dyn MutableSnapshot<ThreadRef>>>);

    impl Deref for SnapshotRef {
        type Target = Box<dyn Snapshot<ThreadRef>>;

        fn deref(&self) -> &Self::Target {
            &self
        }
    }

    impl Deref for MutableSnapshotRef {
        type Target = Box<dyn MutableSnapshot<ThreadRef>>;

        fn deref(&self) -> &Self::Target {
            &self
        }
    }
}
fn as_snapshot<Ref: SnapshotRefType>(r: MutableSnapshotRef<Ref>) -> SnapshotRef<Ref>
where
    SnapshotRef<Ref>: From<AsSnapshotRef<Ref>>,
{
    SnapshotRef::<Ref>::from(AsSnapshotRef(r))
}

pub struct AsSnapshotRef<Ref: SnapshotRefType>(MutableSnapshotRef<Ref>);

impl<Ref: SnapshotRefType> Sealed for AsSnapshotRef<Ref> {}

impl<Ref: SnapshotRefType> Snapshot<Ref> for AsSnapshotRef<Ref> {
    fn parent(&self) -> Option<Ref::SnapshotRef> {
        todo!()
    }

    fn id(&self) -> SnapshotId {
        todo!()
    }

    fn is_invalid_id(&self, snapshot_id: SnapshotId) -> bool {
        todo!()
    }

    fn take_snapshot(&self, this: SnapshotRef<Ref>) -> SnapshotRef<Ref> {
        todo!()
    }

    fn enter(&self, block: Box<dyn FnOnce()>) {
        todo!()
    }
}

// impl<T: AsRef<dyn Snapshot<Ref>> + Sealed, Ref: SnapshotRefType> Snapshot<Ref> for T {
//     fn parent(&self) -> Option<Ref::SnapshotRef> {
//         self.as_ref().parent()
//     }
//
//     fn id(&self) -> SnapshotId {
//         self.as_ref().id()
//     }
//
//     fn is_invalid_id(&self, snapshot_id: SnapshotId) -> bool {
//         self.as_ref().is_invalid_id(snapshot_id)
//     }
//
//     fn take_snapshot(&self) -> SnapshotRef<ThreadRef> {
//         self.as_ref().take_snapshot()
//     }
// }

pub struct MutableSnapshotImpl {
    parent: Option<MutableSnapshotRef<ThreadRef>>,
    id: RefCell<SnapshotId>,

    invalid_snapshots: RefCell<SnapshotIdSet>,
    modified: RefCell<BTreeSet<StateObjectPtr>>,
    applied: RefCell<bool>,
    previous_ids: RefCell<SnapshotIdSet>,

    read_observers: RefCell<Option<ObserverFn>>,
    write_observers: RefCell<Option<ObserverFn>>,
}

impl MutableSnapshotImpl {
    pub fn new(
        id: SnapshotId,
        invalid_snapshots: SnapshotIdSet,
        parent: MutableSnapshotRef<ThreadRef>,
    ) -> Self {
        Self {
            parent: Some(parent),
            id: id.into(),
            read_observers: Default::default(),
            write_observers: Default::default(),
            invalid_snapshots: invalid_snapshots.into(),
            previous_ids: RefCell::new(SnapshotIdSet::empty()),
            modified: Default::default(),
            applied: Default::default(),
        }
    }

    pub fn is_invalid(&self, id: SnapshotId) -> bool {
        self.invalid_snapshots.borrow().contains(id)
    }
}

impl Sealed for MutableSnapshotImpl {}

impl Snapshot<ThreadRef> for MutableSnapshotImpl {
    fn parent(&self) -> Option<SnapshotRef<ThreadRef>> {
        todo!()
        //self.parent.clone().map(|p| as_snapshot::<ThreadRef>(p))
    }

    fn id(&self) -> SnapshotId {
        self.id.borrow().clone()
    }

    fn is_invalid_id(&self, snapshot_id: SnapshotId) -> bool {
        self.invalid_snapshots.borrow().contains(snapshot_id)
    }

    fn take_snapshot(&self, this: SnapshotRef<ThreadRef>) -> SnapshotRef<ThreadRef> {
        self.advance();

        SnapshotRef::<ThreadRef>::new(SnapshotImpl {
            parent: Some(this),
            id: NEXT_SNAPSHOT_ID.with(|next| SnapshotId(next.fetch_add(1, Relaxed))),
            invalid_snapshots: Default::default(),
        })
    }

    fn enter(&self, block: Box<dyn FnOnce()>) {
        todo!()
    }
}

impl MutableSnapshot<ThreadRef> for MutableSnapshotImpl {
    fn parent_mutable(&self) -> Option<SnapshotRef<ThreadRef>> {
        todo!()
        //self.parent.clone()
    }

    fn apply(&self) -> Result<(), SnapshotApplyError> {
        OPEN_SNAPSHOTS.with(|set| set.borrow_mut().remove(self.id()));

        let modified = self.modified.borrow().clone();
        if !modified.is_empty() {
            if let Some(parent_modified) = self.parent.as_ref().map(|p| p.modified()) {
                if modified.intersection(&parent_modified).count() != 0 {
                    return Err(SnapshotApplyError::ConflictingWrites);
                }
            }
        }

        // TODO: apply records to parent snapshot
        Ok(())
    }

    fn record_write(&self, obj: StateObjectPtr) {
        self.modified.borrow_mut().insert(obj);
    }

    fn advance(&self) {
        if *self.applied.borrow() {
            return;
        }

        let previous = self.id();
        let next_id = NEXT_SNAPSHOT_ID.with(|next| SnapshotId(next.fetch_add(1, Relaxed)));

        OPEN_SNAPSHOTS.with_borrow_mut(|open_snapshots| open_snapshots.add(next_id));
        self.invalid_snapshots
            .borrow_mut()
            .extend(((previous.0 + 1)..next_id.0).map(SnapshotId));
        self.previous_ids.borrow_mut().add(previous);

        self.id.replace(next_id);
    }

    fn modified(&self) -> BTreeSet<StateObjectPtr> {
        self.modified.borrow().clone()
    }

    fn with_modified(&self, block: Box<dyn FnOnce(&mut BTreeSet<StateObjectPtr>)>) {
        block(&mut *self.modified.borrow_mut())
    }

    fn take_mutable_snapshot(&self) -> MutableSnapshotRef<ThreadRef> {
        todo!()
    }
}

impl Drop for MutableSnapshotImpl {
    fn drop(&mut self) {
        OPEN_SNAPSHOTS.with_borrow_mut(|open| {
            for id in self.previous_ids.get_mut().ids.iter() {
                open.remove(*id)
            }
        });
    }
}

pub struct SnapshotImpl<Ref: SnapshotRefType> {
    parent: Option<Ref::SnapshotRef>,
    id: SnapshotId,
    invalid_snapshots: SnapshotIdSet,
}

impl<Ref: SnapshotRefType> Sealed for SnapshotImpl<Ref> {}

impl<Ref: SnapshotRefType + 'static> Snapshot<Ref> for SnapshotImpl<Ref> {
    fn parent(&self) -> Option<Ref::SnapshotRef> {
        self.parent.clone()
    }

    fn id(&self) -> SnapshotId {
        self.id
    }

    fn is_invalid_id(&self, snapshot_id: SnapshotId) -> bool {
        self.invalid_snapshots.contains(snapshot_id)
    }

    fn take_snapshot(&self, this: SnapshotRef<Ref>) -> SnapshotRef<Ref> {
        Ref::snapshot_ref(SnapshotImpl {
            parent: Some(this),
            id: self.id(),
            invalid_snapshots: self.invalid_snapshots.clone(),
        })
    }

    fn enter(&self, block: Box<dyn FnOnce()>) {
        todo!()
    }
}

thread_local! {
    static CURRENT_SNAPSHOT: RefCell<Option<Rc<Box<dyn MutableSnapshot<ThreadRef>>>>> = RefCell::new(None);
    static NEXT_SNAPSHOT_ID: AtomicUsize = AtomicUsize::new(SnapshotId::CREATED.0 + 1);
    static OPEN_SNAPSHOTS: RefCell<SnapshotIdSet> = RefCell::new(SnapshotIdSet::empty());
}

pub struct GlobalSnapshot {
    id: Mutex<SnapshotId>,
    invalid_snapshots: Mutex<SnapshotIdSet>,
    modified: Mutex<BTreeSet<StateObjectPtr>>,
}

impl GlobalSnapshot {
    const fn new() -> GlobalSnapshot {
        Self {
            id: Mutex::new(SnapshotId::CREATED),
            invalid_snapshots: Mutex::new(SnapshotIdSet::empty()),
            modified: Mutex::new(BTreeSet::new()),
        }
    }

    pub fn get() -> &'static GlobalSnapshot {
        static GLOBAL_SNAPSHOT: GlobalSnapshot = GlobalSnapshot::new();
        &GLOBAL_SNAPSHOT
    }
}

impl Sealed for GlobalSnapshot {}

impl Snapshot<SyncRef> for GlobalSnapshot {
    fn parent(&self) -> Option<SnapshotRef<SyncRef>> {
        None
    }

    fn id(&self) -> SnapshotId {
        self.id.lock().unwrap().clone()
    }

    fn is_invalid_id(&self, snapshot_id: SnapshotId) -> bool {
        self.invalid_snapshots.lock().unwrap().contains(snapshot_id)
    }

    fn take_snapshot(&self, this: SnapshotRef<SyncRef>) -> SnapshotRef<SyncRef> {
        self.advance();
        Arc::new(Box::new(SnapshotImpl {
            parent: None,
            id: NEXT_SNAPSHOT_ID.with(|next| SnapshotId(next.fetch_add(1, Relaxed))),
            invalid_snapshots: Default::default(),
        }))
    }

    fn enter(&self, block: Box<dyn FnOnce()>) {
        todo!()
    }
}

impl MutableSnapshot<SyncRef> for GlobalSnapshot {
    fn parent_mutable(&self) -> Option<SnapshotRef<SyncRef>> {
        None
    }

    fn apply(&self) -> Result<(), SnapshotApplyError> {
        Ok(self.advance())
    }

    fn record_write(&self, obj: StateObjectPtr) {
        self.modified.lock().unwrap().insert(obj);
    }

    fn advance(&self) {
        todo!()
    }

    fn modified(&self) -> BTreeSet<StateObjectPtr> {
        self.modified.lock().unwrap().clone()
    }

    fn with_modified(&self, block: Box<dyn FnOnce(&mut BTreeSet<StateObjectPtr>)>) {
        block(&mut *self.modified.lock().unwrap())
    }

    fn take_mutable_snapshot(&self) -> MutableSnapshotRef<SyncRef> {
        todo!()
    }
}

pub enum CurrentSnapshot {
    Thread(MutableSnapshotRef<ThreadRef>),
    Global(&'static GlobalSnapshot),
}

impl CurrentSnapshot {
    pub fn as_thread_snapshot(&self) -> Option<&dyn Snapshot<ThreadRef>> {
        self.as_mutable_thread_snapshot().map(|s| s.as_ref())
    }

    pub fn as_mutable_thread_snapshot(&self) -> Option<&dyn MutableSnapshot<ThreadRef>> {
        match self {
            CurrentSnapshot::Thread(t) => Some(&***t),
            _ => None,
        }
    }
}

impl Sealed for CurrentSnapshot {}

pub fn current_snapshot() -> CurrentSnapshot {
    CURRENT_SNAPSHOT
        .with_borrow(|current| current.clone())
        .map(|rc| CurrentSnapshot::Thread(threaded::MutableSnapshotRef(rc)))
        .unwrap_or_else(|| CurrentSnapshot::Global(GlobalSnapshot::get()))
}

pub fn take_snapshot() -> Rc<dyn Snapshot<ThreadRef>> {
    todo!()
    //current_snapshot().take_snapshot()
}

pub fn take_mutable_snapshot() -> MutableSnapshotRef<ThreadRef> {
    todo!()
    //current_snapshot().take_mutable_snapshot()
}

#[derive(Default, Clone)]
pub struct SnapshotIdSet {
    // TODO: this could be a bitset like compose's impl
    ids: BTreeSet<SnapshotId>,
}

impl SnapshotIdSet {
    pub const fn empty() -> SnapshotIdSet {
        Self {
            ids: BTreeSet::new(),
        }
    }

    pub fn contains(&self, id: SnapshotId) -> bool {
        self.ids.contains(&id)
    }

    pub fn add(&mut self, id: SnapshotId) {
        self.ids.insert(id);
    }

    pub fn remove(&mut self, id: SnapshotId) {
        self.ids.remove(&id);
    }
}

impl Extend<SnapshotId> for SnapshotIdSet {
    fn extend<T: IntoIterator<Item = SnapshotId>>(&mut self, ids: T) {
        for id in ids {
            self.add(id);
        }
    }
}
