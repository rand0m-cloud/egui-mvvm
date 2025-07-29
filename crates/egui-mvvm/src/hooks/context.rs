use crate::view_model::{ViewModel, ViewModelHandle, ViewModelMutRef, ViewModelRef};
use egui::{ParentUiId, Ui};

pub trait Context: ViewModel {}

struct ContextHandle<T>(pub ViewModelHandle<T>);

impl<T> Clone for ContextHandle<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

pub trait UseContext {
    fn provide_context<T: Context>(&mut self, context: impl FnOnce() -> ViewModelHandle<T>);
    fn get_context<T: Context>(&mut self) -> ViewModelHandle<T>;

    fn use_context<T: Context>(&mut self) -> ViewModelRef<T> {
        self.get_context().get()
    }

    fn use_context_mut<T: Context>(&mut self) -> ViewModelMutRef<T> {
        self.get_context().get_mut()
    }
}

impl UseContext for Ui {
    fn provide_context<T: Context>(&mut self, context: impl FnOnce() -> ViewModelHandle<T>) {
        self.memory_mut(|mem| {
            mem.data
                .get_temp_mut_or_insert_with::<ContextHandle<T>>(self.id(), || {
                    ContextHandle(context())
                });
        });
    }

    fn get_context<T: Context>(&mut self) -> ViewModelHandle<T> {
        self.memory_mut(|mem| {
            let mut id = self.id();

            // Walk up the Ui tree until we find the context handle.
            loop {
                let vm = mem.data.get_temp::<ContextHandle<T>>(id);
                if let Some(vm) = vm {
                    break vm.0;
                } else if let Some(parent) = mem.data.get_temp::<ParentUiId>(id) {
                    id = parent.0;
                } else {
                    panic!(
                        "Could not find a context value for {} in the Ui tree.",
                        std::any::type_name::<T>()
                    );
                }
            }
        })
    }
}
