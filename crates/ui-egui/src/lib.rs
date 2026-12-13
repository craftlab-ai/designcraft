use designcraft_canvas::{CanvasProject, DeviceKind, UiNodeKind};
use designcraft_engine::{Command, Engine};
use designcraft_export::export_screen_html;
use designcraft_tokens::DesignTokens;
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect as ERect, Stroke as EStroke, Vec2};

const BG_DARK: Color32 = Color32::from_rgb(10, 10, 11);
const SURFACE: Color32 = Color32::from_rgb(18, 19, 22);
const SURFACE_2: Color32 = Color32::from_rgb(25, 27, 32);
const LINE: Color32 = Color32::from_rgb(37, 40, 48);
const LIME: Color32 = Color32::from_rgb(200, 245, 66);
const INK: Color32 = Color32::from_rgb(246, 247, 242);
const MUTED: Color32 = Color32::from_rgb(161, 167, 179);

pub struct DesignCraftApp {
    engine: Engine,
    prompt: String,
    chat_log: Vec<(String, String)>,
    pan: Vec2,
    zoom: f32,
    show_html: bool,
    html_preview: String,
    status_msg: String,
}

impl Default for DesignCraftApp {
    fn default() -> Self {
        let mut engine = Engine::new(CanvasProject::new("fintech-onboarding"));
        let _ = engine.execute(Command::UpdateTokens {
            tokens: DesignTokens {
                primary: "#C8F542".into(),
                surface: "#121316".into(),
                text: "#F6F7F2".into(),
                muted: "#A1A7B3".into(),
                font_family: "Inter".into(),
                radius_md: 12.0,
                spacing_unit: 8.0,
            },
        });
        if let Ok(Some(s1)) = engine.execute(Command::AddScreen {
            name: "Landing Hero".into(),
            device: DeviceKind::Desktop,
            x: 36.0,
            y: 44.0,
        }) {
            let _ = engine.execute(Command::AddNode {
                screen_id: s1,
                kind: UiNodeKind::Header {
                    title: "CraftPay Studio".into(),
                },
            });
            let _ = engine.execute(Command::AddNode {
                screen_id: s1,
                kind: UiNodeKind::Hero {
                    headline: "Instant Treasury for Modern Teams".into(),
                    subtitle: "Zero-latency payouts, automated reconciliation, native speed.".into(),
                    cta: "Launch Workspace".into(),
                },
            });
            let _ = engine.execute(Command::AddNode {
                screen_id: s1,
                kind: UiNodeKind::Card {
                    title: "99.99% Uptime SLA".into(),
                    body: "Real-time settlement across 40+ currencies.".into(),
                },
            });

            if let Ok(Some(s2)) = engine.execute(Command::AddScreen {
                name: "Mobile Checkout".into(),
                device: DeviceKind::Mobile,
                x: 410.0,
                y: 44.0,
            }) {
                let _ = engine.execute(Command::AddNode {
                    screen_id: s2,
                    kind: UiNodeKind::Header {
                        title: "Checkout".into(),
                    },
                });
                let _ = engine.execute(Command::AddNode {
                    screen_id: s2,
                    kind: UiNodeKind::Card {
                        title: "Pro Plan · $29/mo".into(),
                        body: "Unlimited flows, live tokens & MCP export.".into(),
                    },
                });
                let _ = engine.execute(Command::AddNode {
                    screen_id: s2,
                    kind: UiNodeKind::Button {
                        label: "Confirm Payment".into(),
                    },
                });
                let _ = engine.execute(Command::ConnectFlow {
                    from_screen: s1,
                    to_screen: s2,
                    label: "Launch CTA →".into(),
                });
            }
        }
        let html_preview = engine
            .project()
            .screens
            .first()
            .map(|s| export_screen_html(engine.project(), s))
            .unwrap_or_default();
        Self {
            engine,
            prompt: String::new(),
            chat_log: vec![(
                "DesignCraft AI".into(),
                "Infinite canvas ready. Describe any UI flow by text or voice — every edit runs through reversible commands & MCP (`ui_execute`).".into(),
            )],
            pan: Vec2::ZERO,
            zoom: 1.0,
            show_html: false,
            html_preview,
            status_msg: "Ready · 100% Native Rust (egui) · Infinite Canvas".into(),
        }
    }
}

impl DesignCraftApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_craftlab_theme(&cc.egui_ctx);
        Self::default()
    }

    fn refresh_export(&mut self) {
        self.html_preview = self
            .engine
            .project()
            .screens
            .first()
            .map(|s| export_screen_html(self.engine.project(), s))
            .unwrap_or_default();
    }

    fn run_ai_prompt(&mut self, text: String) {
        self.chat_log.push(("You".into(), text.clone()));
        let count = self.engine.project().screens.len();
        let prev_id = self.engine.project().screens.last().map(|s| s.id);
        let is_mobile = text.to_lowercase().contains("mobile") || count % 2 == 1;
        let x = 36.0 + (count as f32) * 340.0;
        let y = if count % 2 == 0 { 44.0 } else { 70.0 };

        if let Ok(Some(screen_id)) = self.engine.execute(Command::AddScreen {
            name: if is_mobile {
                format!("AI Mobile #{}", count + 1)
            } else {
                format!("AI Screen #{}", count + 1)
            },
            device: if is_mobile { DeviceKind::Mobile } else { DeviceKind::Desktop },
            x,
            y,
        }) {
            let _ = self.engine.execute(Command::AddNode {
                screen_id,
                kind: UiNodeKind::Header {
                    title: "DesignCraft Flow".into(),
                },
            });
            let _ = self.engine.execute(Command::AddNode {
                screen_id,
                kind: UiNodeKind::Hero {
                    headline: text.clone(),
                    subtitle: "Generated live on the infinite canvas via registered engine command.".into(),
                    cta: "Continue".into(),
                },
            });
            if let Some(from) = prev_id {
                let _ = self.engine.execute(Command::ConnectFlow {
                    from_screen: from,
                    to_screen: screen_id,
                    label: "Next →".into(),
                });
            }
            self.refresh_export();
            self.status_msg = format!("AI spawned screen #{screen_id} and linked flow");
            self.chat_log.push((
                "DesignCraft AI".into(),
                format!("Created screen #{screen_id} linked to your flow. HTML/CSS export updated automatically."),
            ));
        }
    }
}

fn parse_hex(hex: &str, fallback: Color32) -> Color32 {
    let h = hex.trim_start_matches('#');
    if h.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&h[0..2], 16),
            u8::from_str_radix(&h[2..4], 16),
            u8::from_str_radix(&h[4..6], 16),
        ) {
            return Color32::from_rgb(r, g, b);
        }
    }
    fallback
}

fn apply_craftlab_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_DARK;
    visuals.panel_fill = SURFACE;
    visuals.faint_bg_color = SURFACE_2;
    visuals.extreme_bg_color = BG_DARK;
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.noninteractive.bg_stroke = EStroke::new(1.0_f32, LINE);
    visuals.widgets.noninteractive.fg_stroke = EStroke::new(1.0_f32, INK);
    visuals.widgets.inactive.bg_fill = SURFACE_2;
    visuals.widgets.inactive.bg_stroke = EStroke::new(1.0_f32, LINE);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(35, 39, 48);
    visuals.widgets.hovered.bg_stroke = EStroke::new(1.0_f32, LIME);
    visuals.widgets.active.bg_fill = LIME;
    visuals.widgets.active.fg_stroke = EStroke::new(1.0_f32, BG_DARK);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(200, 245, 66, 45);
    visuals.selection.stroke = EStroke::new(1.0_f32, LIME);
    ctx.set_visuals(visuals);
}

impl eframe::App for DesignCraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("toolbar")
            .exact_height(46.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.colored_label(LIME, egui::RichText::new("■").strong().size(15.0));
                    ui.label(egui::RichText::new("DesignCraft").strong().size(16.0).color(INK));
                    ui.label(egui::RichText::new("/ CraftLab AI").size(12.5).color(MUTED));
                    ui.separator();

                    if ui.button("+ Desktop").clicked() {
                        let count = self.engine.project().screens.len();
                        let prev = self.engine.project().screens.last().map(|s| s.id);
                        if let Ok(Some(id)) = self.engine.execute(Command::AddScreen {
                            name: format!("Dashboard {}", count + 1),
                            device: DeviceKind::Desktop,
                            x: 36.0 + count as f32 * 340.0,
                            y: 44.0,
                        }) {
                            let _ = self.engine.execute(Command::AddNode {
                                screen_id: id,
                                kind: UiNodeKind::Header {
                                    title: format!("Dashboard {}", count + 1),
                                },
                            });
                            let _ = self.engine.execute(Command::AddNode {
                                screen_id: id,
                                kind: UiNodeKind::Card {
                                    title: "Live Revenue".into(),
                                    body: "$148,290 (+24.8% MoM)".into(),
                                },
                            });
                            if let Some(from) = prev {
                                let _ = self.engine.execute(Command::ConnectFlow {
                                    from_screen: from,
                                    to_screen: id,
                                    label: "Navigate →".into(),
                                });
                            }
                            self.refresh_export();
                            self.status_msg = format!("Added Desktop screen #{id}");
                        }
                    }
                    if ui.button("+ Mobile").clicked() {
                        let count = self.engine.project().screens.len();
                        if let Ok(Some(id)) = self.engine.execute(Command::AddScreen {
                            name: format!("Mobile {}", count + 1),
                            device: DeviceKind::Mobile,
                            x: 36.0 + count as f32 * 340.0,
                            y: 80.0,
                        }) {
                            let _ = self.engine.execute(Command::AddNode {
                                screen_id: id,
                                kind: UiNodeKind::Header {
                                    title: "Mobile App".into(),
                                },
                            });
                            let _ = self.engine.execute(Command::AddNode {
                                screen_id: id,
                                kind: UiNodeKind::Button {
                                    label: "Get Started".into(),
                                },
                            });
                            self.refresh_export();
                            self.status_msg = format!("Added Mobile screen #{id}");
                        }
                    }
                    ui.separator();
                    if ui.button("Undo").clicked() && self.engine.undo().is_ok() {
                        self.refresh_export();
                        self.status_msg = "Undid last canvas command".into();
                    }
                    if ui.button("Redo").clicked() && self.engine.redo().is_ok() {
                        self.refresh_export();
                        self.status_msg = "Redid canvas command".into();
                    }
                    ui.separator();
                    ui.checkbox(&mut self.show_html, "HTML Export");
                });
            });

        egui::TopBottomPanel::bottom("statusbar")
            .exact_height(28.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.colored_label(LIME, "●");
                    ui.label(egui::RichText::new(&self.status_msg).size(12.0).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Screens: {} · Flows: {} · Zoom: {:.0}%",
                                self.engine.project().screens.len(),
                                self.engine.project().flows.len(),
                                self.zoom * 100.0
                            ))
                            .size(12.0)
                            .color(MUTED),
                        );
                    });
                });
            });

        egui::SidePanel::left("tokens")
            .default_width(225.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.label(egui::RichText::new("LIVING DESIGN TOKENS").size(11.0).strong().color(LIME));
                ui.add_space(4.0);

                let presets = [
                    ("CraftLab Lime", "#C8F542", "#121316"),
                    ("Ocean Indigo", "#3B82F6", "#0F172A"),
                    ("Sunset Coral", "#F43F5E", "#1A1216"),
                ];
                for (name, primary, surface) in presets {
                    if ui.button(name).clicked() {
                        let mut next = self.engine.project().tokens.clone();
                        next.primary = primary.into();
                        next.surface = surface.into();
                        let _ = self.engine.execute(Command::UpdateTokens { tokens: next });
                        self.refresh_export();
                        self.status_msg = format!("Switched design system to {name}");
                    }
                }

                ui.add_space(8.0);
                let t = &self.engine.project().tokens;
                ui.label(egui::RichText::new(format!("Primary: {}", t.primary)).size(12.0).color(INK));
                ui.label(egui::RichText::new(format!("Surface: {}", t.surface)).size(12.0).color(MUTED));
                ui.label(egui::RichText::new(format!("Font: {} · r={}px", t.font_family, t.radius_md)).size(12.0).color(MUTED));

                ui.add_space(10.0);
                ui.separator();
                ui.label(egui::RichText::new("SCREENS IN FLOW").size(11.0).strong().color(LIME));
                ui.add_space(4.0);
                for s in &self.engine.project().screens {
                    let kind = match s.device {
                        DeviceKind::Desktop => "🖥",
                        DeviceKind::Mobile => "📱",
                    };
                    ui.label(egui::RichText::new(format!("{kind} #{} {} ({} nodes)", s.id, s.name, s.nodes.len())).size(12.5).color(INK));
                }
            });

        egui::SidePanel::right("chat")
            .default_width(295.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.label(egui::RichText::new("AI & VOICE · ANTIGRAVITY").size(11.0).strong().color(LIME));
                ui.label(egui::RichText::new("MCP `ui_execute` + Living Tokens").size(11.5).color(MUTED));
                ui.separator();

                ui.label(egui::RichText::new("Quick Prompts:").size(11.5).color(MUTED));
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("Add Analytics Dashboard").clicked() {
                        self.run_ai_prompt("Analytics Dashboard with live KPIs".into());
                    }
                    if ui.small_button("Add Mobile Sign-Up").clicked() {
                        self.run_ai_prompt("Mobile Sign-Up flow with biometric CTA".into());
                    }
                });
                ui.separator();

                egui::ScrollArea::vertical()
                    .max_height(460.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for (who, msg) in &self.chat_log {
                            egui::Frame::new()
                                .fill(if who == "You" { SURFACE_2 } else { BG_DARK })
                                .stroke(EStroke::new(1.0_f32, LINE))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(8.0)
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(who)
                                            .size(11.5)
                                            .strong()
                                            .color(if who == "You" { INK } else { LIME }),
                                    );
                                    ui.label(egui::RichText::new(msg).size(12.5).color(INK));
                                });
                            ui.add_space(6.0);
                        }
                    });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.prompt)
                                .hint_text("Generate a screen or flow...")
                                .desired_width(198.0),
                        );
                        if (ui.button("Generate").clicked()
                            || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))))
                            && !self.prompt.trim().is_empty()
                        {
                            let text = std::mem::take(&mut self.prompt);
                            self.run_ai_prompt(text);
                        }
                    });
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let avail = ui.available_rect_before_wrap();
            let canvas_rect = if self.show_html {
                ERect::from_min_max(avail.min, Pos2::new(avail.max.x, avail.max.y - 160.0))
            } else {
                avail
            };

            let resp = ui.allocate_rect(canvas_rect, egui::Sense::drag());
            if resp.dragged() {
                self.pan += resp.drag_delta();
            }

            let painter = ui.painter_at(canvas_rect);
            painter.rect_filled(canvas_rect, CornerRadius::ZERO, BG_DARK);

            // Infinite dot grid
            let spacing = 28.0 * self.zoom;
            let start_x = canvas_rect.min.x + (self.pan.x % spacing);
            let start_y = canvas_rect.min.y + (self.pan.y % spacing);
            let mut y = start_y;
            while y < canvas_rect.max.y {
                let mut x = start_x;
                while x < canvas_rect.max.x {
                    painter.circle_filled(Pos2::new(x, y), 1.1, Color32::from_rgb(38, 42, 52));
                    x += spacing;
                }
                y += spacing;
            }

            let tokens = &self.engine.project().tokens;
            let primary_col = parse_hex(&tokens.primary, LIME);
            let surface_col = parse_hex(&tokens.surface, SURFACE);

            // Map screen rects for flow connectors
            let mut rects: Vec<(u64, ERect)> = Vec::new();
            for s in &self.engine.project().screens {
                let w = match s.device {
                    DeviceKind::Desktop => 310.0 * self.zoom,
                    DeviceKind::Mobile => 210.0 * self.zoom,
                };
                let h = 390.0 * self.zoom;
                let min = canvas_rect.min + self.pan + Vec2::new(s.x * self.zoom, s.y * self.zoom);
                let r = ERect::from_min_size(min, Vec2::new(w, h));
                rects.push((s.id, r));
            }

            // Draw flow connectors first
            for flow in &self.engine.project().flows {
                if let (Some((_, a)), Some((_, b))) = (
                    rects.iter().find(|(id, _)| *id == flow.from_screen),
                    rects.iter().find(|(id, _)| *id == flow.to_screen),
                ) {
                    let p0 = Pos2::new(a.max.x, a.center().y);
                    let p1 = Pos2::new(b.min.x, b.center().y);
                    painter.line_segment([p0, p1], EStroke::new(2.0_f32, primary_col));
                    painter.circle_filled(p1, 4.0, primary_col);
                    let mid = Pos2::new((p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5 - 12.0);
                    painter.text(
                        mid,
                        egui::Align2::CENTER_CENTER,
                        &flow.label,
                        egui::FontId::proportional(11.0),
                        primary_col,
                    );
                }
            }

            // Draw screens
            for (s, (_, r)) in self.engine.project().screens.iter().zip(rects.iter()) {
                // Title label above frame
                painter.text(
                    Pos2::new(r.min.x + 2.0, r.min.y - 16.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{} · {}×{}", s.name, s.width as u32, s.height as u32),
                    egui::FontId::proportional(11.5),
                    MUTED,
                );

                // Device frame
                painter.rect_filled(*r, CornerRadius::same(14), surface_col);
                painter.rect_stroke(*r, CornerRadius::same(14), EStroke::new(1.5_f32, LINE), egui::StrokeKind::Outside);

                let mut cursor_y = r.min.y + 14.0;
                let pad = 14.0;
                for node in &s.nodes {
                    match &node.kind {
                        UiNodeKind::Header { title } => {
                            let hr = ERect::from_min_size(Pos2::new(r.min.x + pad, cursor_y), Vec2::new(r.width() - pad * 2.0, 26.0));
                            painter.rect_filled(hr, CornerRadius::same(6), SURFACE_2);
                            painter.circle_filled(Pos2::new(hr.min.x + 10.0, hr.center().y), 4.0, primary_col);
                            painter.text(
                                Pos2::new(hr.min.x + 22.0, hr.center().y),
                                egui::Align2::LEFT_CENTER,
                                title,
                                egui::FontId::proportional(12.0),
                                INK,
                            );
                            cursor_y += 36.0;
                        }
                        UiNodeKind::Hero { headline, subtitle, cta } => {
                            let hr = ERect::from_min_size(Pos2::new(r.min.x + pad, cursor_y), Vec2::new(r.width() - pad * 2.0, 126.0));
                            painter.rect_filled(hr, CornerRadius::same(10), BG_DARK);
                            painter.rect_stroke(hr, CornerRadius::same(10), EStroke::new(1.0_f32, LINE), egui::StrokeKind::Inside);
                            let short_h: String = headline.chars().take(34).collect();
                            painter.text(
                                Pos2::new(hr.min.x + 12.0, hr.min.y + 24.0),
                                egui::Align2::LEFT_CENTER,
                                short_h,
                                egui::FontId::proportional(13.5),
                                INK,
                            );
                            let short_s: String = subtitle.chars().take(42).collect();
                            painter.text(
                                Pos2::new(hr.min.x + 12.0, hr.min.y + 52.0),
                                egui::Align2::LEFT_CENTER,
                                short_s,
                                egui::FontId::proportional(10.5),
                                MUTED,
                            );
                            let btn_r = ERect::from_min_size(Pos2::new(hr.min.x + 12.0, hr.min.y + 82.0), Vec2::new(124.0, 28.0));
                            painter.rect_filled(btn_r, CornerRadius::same(8), primary_col);
                            painter.text(
                                btn_r.center(),
                                egui::Align2::CENTER_CENTER,
                                cta,
                                egui::FontId::proportional(11.5),
                                BG_DARK,
                            );
                            cursor_y += 136.0;
                        }
                        UiNodeKind::Card { title, body } => {
                            let cr = ERect::from_min_size(Pos2::new(r.min.x + pad, cursor_y), Vec2::new(r.width() - pad * 2.0, 74.0));
                            painter.rect_filled(cr, CornerRadius::same(10), SURFACE_2);
                            painter.rect_stroke(cr, CornerRadius::same(10), EStroke::new(1.0_f32, LINE), egui::StrokeKind::Inside);
                            painter.text(
                                Pos2::new(cr.min.x + 12.0, cr.min.y + 22.0),
                                egui::Align2::LEFT_CENTER,
                                title,
                                egui::FontId::proportional(12.5),
                                primary_col,
                            );
                            let short_b: String = body.chars().take(38).collect();
                            painter.text(
                                Pos2::new(cr.min.x + 12.0, cr.min.y + 48.0),
                                egui::Align2::LEFT_CENTER,
                                short_b,
                                egui::FontId::proportional(10.5),
                                MUTED,
                            );
                            cursor_y += 84.0;
                        }
                        UiNodeKind::Button { label } => {
                            let br = ERect::from_min_size(Pos2::new(r.min.x + pad, cursor_y), Vec2::new(r.width() - pad * 2.0, 34.0));
                            painter.rect_filled(br, CornerRadius::same(8), primary_col);
                            painter.text(
                                br.center(),
                                egui::Align2::CENTER_CENTER,
                                label,
                                egui::FontId::proportional(12.0),
                                BG_DARK,
                            );
                            cursor_y += 44.0;
                        }
                    }
                }
            }

            if self.show_html {
                ui.add_space(6.0);
                egui::ScrollArea::vertical().max_height(145.0).show(ui, |ui| {
                    ui.code(&self.html_preview);
                });
            }
        });
    }
}
