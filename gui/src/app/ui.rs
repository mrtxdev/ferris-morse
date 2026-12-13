use super::{Mode, MorseApp};
use crate::theme::{Palette, visuals};
use eframe::egui;

pub(super) fn render(app: &mut MorseApp, ctx: &egui::Context) {
    let colors = Palette::default();
    ctx.set_visuals(visuals(colors));

    egui::CentralPanel::default().show(ctx, |ui| {
        render_header(ui, colors);
        render_direction(ui, app, colors);
        render_input(ui, app, colors);
        render_actions(ui, app, colors);
        render_output(ui, app, ctx, colors);
    });
}

fn render_header(ui: &mut egui::Ui, colors: Palette) {
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.heading(egui::RichText::new("FERRIS MORSE").size(30.0).strong());
        ui.add_space(8.0);
    });
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(16.0);
}

fn render_direction(ui: &mut egui::Ui, app: &mut MorseApp, colors: Palette) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("DIREÇÃO").small().color(colors.muted));
        ui.add_space(12.0);
        if mode_button(ui, "TEXTO > MORSE", app.mode == Mode::Encode, colors.accent) {
            app.mode = Mode::Encode;
            app.copied = false;
        }
        if mode_button(ui, "MORSE > TEXTO", app.mode == Mode::Decode, colors.accent) {
            app.mode = Mode::Decode;
            app.copied = false;
        }
    });
}

fn render_input(ui: &mut egui::Ui, app: &mut MorseApp, colors: Palette) {
    ui.add_space(22.0);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(app.mode.input_label())
                .strong()
                .color(colors.muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(format!("{} CARACTERES", app.input.chars().count()))
                    .small()
                    .color(colors.muted),
            );
        });
    });
    ui.add_space(8.0);
    let input_edit = egui::TextEdit::multiline(&mut app.input)
        .font(egui::TextStyle::Monospace)
        .desired_rows(6)
        .hint_text(app.mode.placeholder())
        .margin(egui::Margin::same(14));
    ui.add_sized([ui.available_width(), 150.0], input_edit);
}

fn render_actions(ui: &mut egui::Ui, app: &mut MorseApp, colors: Palette) {
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let convert =
            egui::Button::new(egui::RichText::new("CONVERTER").strong().color(colors.ink))
                .fill(colors.accent)
                .min_size(egui::vec2(128.0, 38.0));
        if ui.add(convert).clicked() {
            app.convert();
        }
        if ui.button("TROCAR").clicked() {
            app.swap();
        }
        if ui.button("LIMPAR").clicked() {
            app.clear();
        }
    });
}

fn render_output(ui: &mut egui::Ui, app: &mut MorseApp, ctx: &egui::Context, colors: Palette) {
    ui.add_space(22.0);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(app.mode.output_label())
                .strong()
                .color(colors.muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let copy_label = if app.copied { "COPIADO" } else { "COPIAR" };
            if ui
                .add_enabled(!app.output.is_empty(), egui::Button::new(copy_label))
                .clicked()
            {
                ctx.copy_text(app.output.clone());
                app.copied = true;
            }
        });
    });
    ui.add_space(8.0);
    let output_edit = egui::TextEdit::multiline(&mut app.output)
        .font(egui::TextStyle::Monospace)
        .desired_rows(5)
        .interactive(false)
        .margin(egui::Margin::same(14));
    ui.add_sized([ui.available_width(), 126.0], output_edit);
}

fn mode_button(ui: &mut egui::Ui, label: &str, selected: bool, accent: egui::Color32) -> bool {
    let button = if selected {
        egui::Button::new(
            egui::RichText::new(label)
                .strong()
                .color(egui::Color32::from_rgb(25, 34, 30)),
        )
        .fill(accent)
    } else {
        egui::Button::new(label)
    };
    ui.add(button.min_size(egui::vec2(150.0, 34.0))).clicked()
}
