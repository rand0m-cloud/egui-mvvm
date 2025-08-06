use crate::chat_service::ChatService;
use crate::theme::AppTheme;
use egui::{Margin, Response, Ui};
use egui_mvvm::hooks::context::UseContext;
use egui_mvvm::ref_state::RefState;
use egui_mvvm::val_state::ValState;
use egui_mvvm::view_model;

view_model! {
    #[view]
    pub struct IrcConnectView {
        #[viewmodel]
        pub connect: &mut IrcConnectViewModel,
    }

    #[viewmodel(default)]
    pub struct IrcConnectViewModel {
        server_address: RefState<String> = "127.0.0.1".to_string(),
        server_port: RefState<String> = "6667".to_string(),
        a: ValState<u32> = 3
    }
}

impl IrcConnectView {
    pub fn show(&mut self, ui: &mut Ui) -> Response {
        let chat_service = ui.use_context::<ChatService>();
        let theme = ui.use_context::<AppTheme>();

        egui::Frame {
            fill: *theme.brand_primary.value(),
            inner_margin: Margin::same(8),
            ..egui::Frame::NONE
        }
        .show(ui, |ui| {
            ui.allocate_ui(ui.available_size(), |ui| {
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.horizontal_centered(|ui| {
                            ui.vertical(|ui| {
                                ui.colored_label(
                                    *theme.primary_text_on_neutral.value(),
                                    "Server Host",
                                );
                                self.connect
                                    .server_address
                                    .with_mut_for_ui(ui, |ui, addr| ui.text_edit_singleline(addr));
                            });

                            ui.vertical(|ui| {
                                ui.colored_label(
                                    *theme.primary_text_on_neutral.value(),
                                    "Server Port",
                                );
                                self.connect
                                    .server_port
                                    .with_mut_for_ui(ui, |ui, addr| ui.text_edit_singleline(addr));
                            });
                            ui.add_space(ui.available_width());
                        });
                        ui.add_space(ui.available_height());
                    });
                });
            });
        })
        .response
    }
}
