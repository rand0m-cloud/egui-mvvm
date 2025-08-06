use egui_mvvm::ref_state::{RefState, RefStateMutRef, RefStateRef};
use egui_mvvm::view_model;
use irc::client::prelude::*;

pub enum ChatServiceState {
    Uninitialized,
    Connected(Client),
}

impl ChatServiceState {
    pub fn client_mut(&mut self) -> Option<&mut Client> {
        match self {
            Self::Connected(client) => Some(client),
            _ => None,
        }
    }

    pub fn is_uninitialized(&self) -> bool {
        matches!(self, Self::Uninitialized)
    }
}

view_model! {
    #[viewmodel(default, context)]
    pub struct ChatService {
        state: RefState<ChatServiceState> = ChatServiceState::Uninitialized,
        messages: RefState<Vec<String>> = vec![],
    }
}

impl ChatService {
    pub fn state(&self) -> RefStateRef<ChatServiceState> {
        self.state.value()
    }

    pub fn state_mut(&self) -> RefStateMutRef<ChatServiceState> {
        self.state.value_mut_untracked()
    }

    pub fn process_message(&self, msg: Message) {
        self.messages
            .send_modify(|msgs| msgs.push(format!("{msg:?}")));
    }
}
