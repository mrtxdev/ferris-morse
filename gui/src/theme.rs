use eframe::egui;

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub(crate) accent: egui::Color32,
    pub(crate) ink: egui::Color32,
    pub(crate) muted: egui::Color32,
    background: egui::Color32,
    surface: egui::Color32,
    surface_hover: egui::Color32,
    border: egui::Color32,
    text: egui::Color32,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            background: egui::Color32::from_rgb(17, 19, 24),
            surface: egui::Color32::from_rgb(26, 29, 36),
            surface_hover: egui::Color32::from_rgb(38, 43, 54),
            border: egui::Color32::from_rgb(52, 58, 70),
            accent: egui::Color32::from_rgb(247, 76, 0),
            ink: egui::Color32::from_rgb(15, 17, 21),
            text: egui::Color32::from_rgb(238, 240, 244),
            muted: egui::Color32::from_rgb(138, 146, 160),
        }
    }
}

pub(crate) fn visuals(colors: Palette) -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();

    visuals.panel_fill = colors.background;
    visuals.window_fill = colors.surface;
    visuals.extreme_bg_color = egui::Color32::from_rgb(12, 14, 18);
    visuals.faint_bg_color = colors.surface;

    visuals.window_stroke = egui::Stroke::new(1.0_f32, colors.border);
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, colors.border);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, colors.text);

    visuals.selection.bg_fill = colors.accent.gamma_multiply(0.35);
    visuals.selection.stroke = egui::Stroke::new(1.5_f32, colors.accent);

    visuals.widgets.inactive.bg_fill = colors.surface;
    visuals.widgets.inactive.weak_bg_fill = colors.surface;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, colors.border);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, colors.text);

    visuals.widgets.hovered.bg_fill = colors.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = colors.surface_hover;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.2_f32, colors.accent);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, colors.text);

    visuals.widgets.active.bg_fill = colors.accent;
    visuals.widgets.active.weak_bg_fill = colors.accent;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, colors.accent);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5_f32, colors.ink);

    let rounding = egui::CornerRadius::same(8);
    visuals.window_corner_radius = egui::CornerRadius::same(12);
    visuals.widgets.noninteractive.corner_radius = rounding;
    visuals.widgets.inactive.corner_radius = rounding;
    visuals.widgets.hovered.corner_radius = rounding;
    visuals.widgets.active.corner_radius = rounding;

    visuals
}
