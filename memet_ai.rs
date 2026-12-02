
//! MemetAi floating chat panel.
//! UI scaffold: Gemini integration will be added separately.

#[derive(Default)]
pub struct MemetAi {
    pub open: bool,
    draft: String,
    messages: Vec<(String, String)>,
}

impl MemetAi {
    pub fn show(&mut self, ctx: &egui::Context) {
        egui::Area::new(egui::Id::new("memet_ai_launcher"))
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-14.0, 64.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                if ui.button("✦ MemetAi").clicked() {
                    self.open = !self.open;
                }
            });

        if !self.open {
            return;
        }

        egui::Window::new("MemetAi")
            .id(egui::Id::new("memet_ai_window"))
            .open(&mut self.open)
            .default_size([360.0, 460.0])
            .min_size([280.0, 300.0])
            .resizable(true)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label("Asisten AI untuk proyek Rustudio");
                ui.separator();

                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        if self.messages.is_empty() {
                            ui.label("Tulis pertanyaan untuk memulai.");
                        }

                        for (role, message) in &self.messages {
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new(role).strong());
                            ui.label(message);
                        }
                    });

                ui.separator();

                ui.add(
                    egui::TextEdit::multiline(&mut self.draft)
                        .hint_text("Tulis pesan...")
                        .desired_rows(2),
                );

                if ui.button("Kirim").clicked()
                    && !self.draft.trim().is_empty()
                {
                    let message = std::mem::take(&mut self.draft);
                    self.messages.push(("Kamu".into(), message));
                    self.messages.push((
                        "MemetAi".into(),
                        "Koneksi Gemini belum dipasang.".into(),
                    ));
                }

                ui.label("Gemini: belum terhubung");
            });
    }
}
