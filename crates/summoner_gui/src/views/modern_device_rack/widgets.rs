#[cfg(feature = "gui")]
use super::*;

#[cfg(feature = "gui")]
pub(super) fn draw_rotary_dial(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    ring_color: Color32,
    default_val: f32,
) -> egui::Response {
    let size = Vec2::new(38.0, 52.0);
    let (mut resp, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
    let rect = resp.rect;

    if resp.dragged() {
        let delta_y = ui.input(|i| i.pointer.delta().y);
        *value = (*value - delta_y * 0.01).clamp(0.0, 1.0);
    }
    if resp.double_clicked() {
        *value = default_val.clamp(0.0, 1.0);
    }
    if resp.hovered() && !label.is_empty() && label != "---" {
        resp = resp.on_hover_text(format!(
            "{}: {:.0}%\n[Drag to adjust | Double-click to reset | Right-click to automate]",
            label,
            *value * 100.0
        ));
    }

    let center = egui::pos2(rect.center().x, rect.top() + 18.0);
    let radius = 14.0;

    // Background circle
    painter.circle_filled(center, radius, Color32::from_rgb(12, 16, 26));
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(1.0_f32, Color32::from_rgb(28, 40, 60)),
    );

    // Active arc ring (from -135 deg to +135 deg)
    let start_angle = -std::f32::consts::PI * 0.75;
    let end_angle = start_angle + (*value * std::f32::consts::PI * 1.5);

    let arc_steps = 16;
    let mut prev_arc = None;
    for i in 0..=arc_steps {
        let a = start_angle + (i as f32 / arc_steps as f32) * (end_angle - start_angle);
        let pt = egui::pos2(
            center.x + a.cos() * (radius - 1.5),
            center.y + a.sin() * (radius - 1.5),
        );
        if let Some(last) = prev_arc {
            painter.line_segment([last, pt], Stroke::new(2.5_f32, ring_color));
        }
        prev_arc = Some(pt);
    }

    // Pointer notch indicator
    let notch_pt = egui::pos2(
        center.x + end_angle.cos() * (radius - 3.0),
        center.y + end_angle.sin() * (radius - 3.0),
    );
    painter.line_segment([center, notch_pt], Stroke::new(1.5_f32, Color32::WHITE));

    // Label
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 38.0),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(9.0),
        Color32::from_rgb(148, 163, 184),
    );

    resp
}

#[cfg(feature = "gui")]
pub(super) fn draw_vertical_fader(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    default_val: f32,
) -> egui::Response {
    let size = Vec2::new(28.0, 110.0);
    let (mut resp, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
    let rect = resp.rect;

    if resp.dragged() {
        let delta_y = ui.input(|i| i.pointer.delta().y);
        *value = (*value - delta_y * 0.01).clamp(0.0, 1.0);
    }
    if resp.double_clicked() {
        *value = default_val.clamp(0.0, 1.0);
    }
    if resp.hovered() && !label.is_empty() {
        resp = resp.on_hover_text(format!(
            "{}: {:.1}\n[Drag to adjust | Double-click to reset | Right-click to automate]",
            label,
            *value * 10.0
        ));
    }

    let track_x = rect.center().x;
    let track_top = rect.top() + 18.0;
    let track_bottom = rect.bottom() - 16.0;

    // Fader slot track
    painter.line_segment(
        [
            egui::pos2(track_x, track_top),
            egui::pos2(track_x, track_bottom),
        ],
        Stroke::new(2.0_f32, Color32::from_rgb(10, 14, 22)),
    );

    // Fader thumb handle (amber cap)
    let thumb_y = track_bottom - (*value * (track_bottom - track_top));
    let thumb_rect = Rect::from_center_size(egui::pos2(track_x, thumb_y), Vec2::new(18.0, 8.0));
    painter.rect_filled(thumb_rect, 2.0, Color32::from_rgb(245, 158, 11));
    painter.rect_stroke(thumb_rect, 2.0, Stroke::new(1.0_f32, Color32::WHITE));

    // Top Label
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 6.0),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(9.0),
        Color32::from_rgb(148, 163, 184),
    );

    // Bottom Value
    painter.text(
        egui::pos2(rect.center().x, rect.bottom() - 6.0),
        egui::Align2::CENTER_CENTER,
        format!("{:.1}", *value * 10.0),
        FontId::proportional(8.0),
        Color32::from_rgb(200, 215, 235),
    );

    resp
}
