use eframe::egui;
use designcraft_canvas::{CanvasProject, DeviceKind, UiNodeKind};
use designcraft_engine::{Command, Engine};

pub struct DesignCraftApp {
    engine: Engine,
    prompt: String,
    chat_log: Vec<(String, String)>,
}

impl Default for DesignCraftApp {
    fn default() -> Self {
        Self {
            engine: Engine::new(CanvasProject::new("untitled-flow")),
            prompt: String::new(),
            chat_log: vec![(
                "DesignCraft AI".into(),
                "Descreva a interface por texto ou voz. Todas as alterações passam por comandos reversíveis no canvas infinito.".into(),
            )],
        }
    }
}

impl eframe::App for DesignCraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("DesignCraft");
                ui.separator();
                if ui.button("+ Desktop Screen").clicked() {
                    let offset = (self.engine.project().screens.len() as f32) * 320.0;
                    let _ = self.engine.execute(Command::AddScreen {
                        name: format!("Screen {}", self.engine.project().screens.len() + 1),
                        device: DeviceKind::Desktop,
                        x: offset,
                        y: 0.0,
                    });
                }
                if ui.button("+ Mobile Screen").clicked() {
                    let offset = (self.engine.project().screens.len() as f32) * 320.0;
                    let _ = self.engine.execute(Command::AddScreen {
                        name: format!("Mobile {}", self.engine.project().screens.len() + 1),
                        device: DeviceKind::Mobile,
                        x: offset,
                        y: 0.0,
                    });
                }
                if ui.button("Undo").clicked() {
                    let _ = self.engine.undo();
                }
                if ui.button("Redo").clicked() {
                    let _ = self.engine.redo();
                }
            });
        });

        egui::SidePanel::left("tokens").default_width(200.0).show(ctx, |ui| {
            ui.heading("Design System");
            ui.separator();
            let t = &self.engine.project().tokens;
            ui.label(format!("Primary: {}", t.primary));
            ui.label(format!("Surface: {}", t.surface));
            ui.label(format!("Font: {}", t.font_family));
            ui.separator();
            ui.heading("Screens");
            for s in &self.engine.project().screens {
                ui.label(format!("#{} {} ({} nodes)", s.id, s.name, s.nodes.len()));
            }
        });

        egui::SidePanel::right("chat").default_width(300.0).show(ctx, |ui| {
            ui.heading("Chat & Voz (Antigravity Bridge)");
            ui.separator();
            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                for (who, msg) in &self.chat_log {
                    ui.strong(who);
                    ui.label(msg);
                    ui.add_space(6.0);
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                let resp = ui.text_edit_singleline(&mut self.prompt);
                if (ui.button("Gerar").clicked()
                    || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))))
                    && !self.prompt.trim().is_empty()
                {
                    let text = std::mem::take(&mut self.prompt);
                    if let Ok(Some(screen_id)) = self.engine.execute(Command::AddScreen {
                        name: "Prompt Screen".into(),
                        device: DeviceKind::Desktop,
                        x: (self.engine.project().screens.len() as f32) * 320.0,
                        y: 0.0,
                    }) {
                        let _ = self.engine.execute(Command::AddNode {
                            screen_id,
                            kind: UiNodeKind::Hero {
                                headline: text.clone(),
                                subtitle: "Gerado no canvas infinito via comando registrado.".into(),
                                cta: "Começar".into(),
                            },
                        });
                    }
                    self.chat_log.push(("Você".into(), text));
                    self.chat_log.push((
                        "DesignCraft AI".into(),
                        "Tela criada no canvas! Ponte pronta para `agy` CLI + MCP `ui_execute`.".into(),
                    ));
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Infinite Canvas");
            ui.separator();
            ui.label(format!(
                "Screens: {} | Flows: {}",
                self.engine.project().screens.len(),
                self.engine.project().flows.len()
            ));
            for screen in &self.engine.project().screens {
                ui.group(|ui| {
                    ui.strong(format!("{} ({}x{})", screen.name, screen.width, screen.height));
                    for node in &screen.nodes {
                        ui.label(format!("• {:?}", node.kind));
                    }
                });
            }
        });
    }
}
