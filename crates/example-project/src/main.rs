use crate::chat_channels::ChatChannels;
use crate::chat_service::{ChatService, ChatServiceState};
use crate::chat_window::ChatWindow;
use crate::connect::{IrcConnectView, IrcConnectViewModel};
use crate::theme::{AppTheme, ThemeEditor};
use eframe::emath::Align;
use eframe::{CreationContext, NativeOptions};
use egui::{Context, Frame, Layout, Spacing};
use egui_mvvm::hooks::context::UseContext;
use egui_mvvm::hooks::effect::UseEffect;
use egui_mvvm::view_model::{request_repaint_on_change, EguiViewModelExt, EguiViewModelsExt};
use futures::StreamExt;
use log::{error, warn};
use std::mem::discriminant;

pub mod chat_channels;
pub mod chat_service;
pub mod chat_window;
pub mod connect;
pub mod theme;

#[tokio::main]
async fn main() {
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));

    eframe::run_native(
        "egui-mvvm",
        NativeOptions::default(),
        Box::new(move |creation: &CreationContext| Ok(EguiApp::new(&creation.egui_ctx))),
    )
    .unwrap()
}

struct EguiApp {}

impl EguiApp {
    pub fn new(ctx: &Context) -> Box<Self> {
        tokio::spawn(request_repaint_on_change(ctx.clone()));

        Box::new(Self {})
    }
}

impl eframe::App for EguiApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        ctx.memory_mut(|mem| mem.view_models().latch_values());

        root_app(ctx);
    }
}

fn root_app(ctx: &Context) {
    let theme = ctx.fetch_model::<AppTheme>();

    ctx.all_styles_mut(|style| {
        style.spacing = Spacing {
            item_spacing: Default::default(),
            ..Default::default()
        };
    });

    egui::Window::new("Theme Editor").show(ctx, |ui| {
        ThemeEditor {
            theme: theme.get_mut(),
        }
        .show(ui)
    });

    let main_frame = Frame {
        fill: *theme.get().brand_neutral.value(),
        ..Frame::NONE
    };

    egui::CentralPanel::default()
        .frame(main_frame)
        .show(ctx, |ui| {
            let chat_service = ui.fetch_model::<ChatService>();

            ui.provide_context(|| theme.clone());
            ui.provide_context(|| chat_service.clone());

            {
                let chat_service = chat_service.clone();
                let discrim = discriminant::<ChatServiceState>(&chat_service.get().state());

                ui.use_effect(discrim, |_| {
                    let Some(stream) = chat_service
                        .get()
                        .state_mut()
                        .client_mut()
                        .and_then(|c| c.stream().ok())
                    else {
                        return Box::pin(async move {});
                    };

                    Box::pin(async move {
                        stream
                            .for_each(|msg| async {
                                match msg {
                                    Ok(msg) => {
                                        chat_service.get().process_message(msg);
                                    }
                                    Err(e) => {
                                        error!("{e}");
                                    }
                                }
                            })
                            .await;
                    })
                });
            }

            ui.allocate_ui_with_layout(
                ui.available_size(),
                Layout::left_to_right(Align::Center),
                |ui| {
                    if chat_service.get().state().is_uninitialized() {
                        IrcConnectView {
                            connect: ui.fetch_model::<IrcConnectViewModel>().get_mut(),
                        }
                        .show(ui);
                    } else {
                        ChatChannels {
                            chat_service: chat_service.get(),
                        }
                        .show(ui);

                        ChatWindow {
                            // channel_id,
                            chat_window: ui.fetch_model().get_mut(),
                        }
                        .show(ui);
                    }
                },
            );
        });
}
