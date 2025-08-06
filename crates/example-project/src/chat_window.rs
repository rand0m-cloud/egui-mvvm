use crate::chat_service::ChatService;
use crate::theme::AppTheme;
use egui::{Response, RichText, Stroke, Ui};
use egui_mvvm::hooks::context::UseContext;
use egui_mvvm::ref_state::RefState;
use egui_mvvm::view_model;

view_model! {
    #[view]
    pub struct ChatWindow {
        //pub channel_id: ChannelId,
        #[viewmodel]
        pub chat_window: &mut ChatWindowViewModel,
    }

    #[viewmodel(default)]
    pub struct ChatWindowViewModel {
        message_box: RefState<String> = "".to_string(),
    }
}

struct ChatMessageView {
    //message_id: ChatMessageId,
}

impl ChatWindow {
    pub fn show(&mut self, ui: &mut Ui) -> Response {
        let chat_service = ui.get_context::<ChatService>().get();
        let theme = ui.get_context::<AppTheme>().get();

        let channel = "".to_string();
        // chat_service
        //     .channel_name(self.channel_id)
        //     .unwrap_or_default();

        ui.vertical(|ui| {
            ui.add_space(*theme.spacing_unit.value());
            ui.horizontal(|ui| {
                ui.add_space(*theme.spacing_unit.value());
                ui.label(
                    RichText::new(&*channel)
                        .color(*theme.primary_text_on_neutral.value())
                        .strong(),
                );
            });

            ui.add_space(*theme.spacing_unit.value());
            ui.scope(|ui| {
                ui.visuals_mut().widgets.noninteractive.bg_stroke = Stroke::new(
                    0.25 * theme.spacing_unit.value(),
                    *theme.brand_primary.value(),
                );
                ui.separator();
            });
            ui.add_space(2.0 * theme.spacing_unit.value());

            let mut first_message = true;
            ui.vertical(|ui| {
                // chat_service.channel_message_ids(self.channel_id, |messages| {
                //     for message_id in messages.iter().cloned() {
                //         if !first_message {
                //             ui.add_space(2.0 * theme.spacing_unit.value());
                //         } else {
                //             first_message = false;
                //         }
                //
                //         ui.horizontal(|ui| {
                //             ui.add_space(*theme.spacing_unit.value());
                //             ChatMessageView { message_id }.show(ui);
                //         });
                //     }
                // })
            });
        })
        .response
    }
}

impl ChatMessageView {
    pub fn show(&mut self, ui: &mut Ui) {
        let theme = ui.get_context::<AppTheme>().get();
        let chat_service = ui.get_context::<ChatService>().get();

        // chat_service.message(self.message_id, |msg| {
        //     let timestamp = msg
        //         .timestamp
        //         .to_zoned(TimeZone::system())
        //         .strftime("%I:%M %p");
        //
        //     ui.horizontal(|ui| {
        //         // Icon
        //         let (resp, painter) = ui.allocate_painter(
        //             egui::Vec2::from([4.0 * *theme.spacing_unit.value(); 2]),
        //             Sense::empty(),
        //         );
        //         painter.circle(
        //             resp.rect.center(),
        //             1.75 * theme.spacing_unit.value(),
        //             *theme.brand_primary.value(),
        //             Stroke::new(
        //                 0.25 * theme.spacing_unit.value(),
        //                 *theme.brand_secondary.value(),
        //             ),
        //         );
        //         ui.add_space(*theme.spacing_unit.value());
        //
        //         ui.vertical(|ui| {
        //             ui.horizontal(|ui| {
        //                 ui.label(
        //                     RichText::new(&msg.author)
        //                         .color(*theme.primary_text_on_neutral.value())
        //                         .strong(),
        //                 );
        //                 ui.add_space(*theme.spacing_unit.value());
        //                 ui.colored_label(
        //                     *theme.secondary_text_on_neutral.value(),
        //                     timestamp.to_string(),
        //                 );
        //             });
        //             ui.add_space(0.25 * theme.spacing_unit.value());
        //             ui.colored_label(*theme.primary_text_on_neutral.value(), &msg.message);
        //         });
        //     });
        // })
    }
}
