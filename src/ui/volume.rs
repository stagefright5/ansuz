use rune::{
    canvas, col, el, icon, row, text, Color, Cursor, El, LineCap, Shape, ShapeGradient, TextStyle,
    WheelEvent,
};

use crate::icons;
use crate::state::AppState;
use crate::theme::VlcTokens;

/// Visual presentation layout for the shared Figma-inspired cone volume control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConeVolumeVariant {
    /// Bottom player control bar (compact for narrow viewports, full width otherwise).
    BottomBar { compact: bool },
    /// Right inspector "Audio" sidebar tab (full-width cone with 0% / 100% / 200% scale captions).
    Inspector,
}

/// Single shared cone-shaped volume control used in both the bottom control bar and the
/// Inspector "Audio" tab.
pub fn cone_volume_control(s: &AppState, variant: ConeVolumeVariant, t: &VlcTokens) -> El {
    let eff_vol = if s.muted { 0 } else { s.volume };
    let boost_200 = s.settings.allow_volume_boost_200;
    let max_vol = if boost_200 { 200.0 } else { 100.0 };
    let frac = (eff_vol as f32 / max_vol).clamp(0.0, 1.0);
    let pct_color = volume_pct_color(s.muted, eff_vol, t);

    match variant {
        ConeVolumeVariant::BottomBar { compact } => {
            let mute_btn = mute_button("ctrl-mute-btn", s, 26.0, 15.0, t);
            let cone_w = if compact { 60.0 } else { 86.0 };
            let cone_h = if compact { 16.0 } else { 18.0 };
            let cone = cone_slider_track(
                "ctrl-volume-cone",
                cone_w,
                cone_h,
                false,
                eff_vol,
                frac,
                boost_200,
                t,
            );

            let mut vol_row = row().items_center().gap(4.0).child(mute_btn).child(cone);
            if !compact {
                // Fixed-width % readout prevents horizontal seek-bar jitter across 99% <-> 100%.
                vol_row = vol_row.child(
                    row().w(34.0).justify_end().child(
                        text(format!("{eff_vol}%"))
                            .font(TextStyle::new(
                                10.5,
                                if eff_vol > 100 { 600.0 } else { 500.0 },
                            ))
                            .color(pct_color),
                    ),
                );
            }
            vol_row
        }
        ConeVolumeVariant::Inspector => {
            let mute_btn = mute_button("insp-mute-btn", s, 28.0, 15.0, t);
            let cone = cone_slider_track(
                "insp-volume-cone",
                200.0,
                26.0,
                true,
                eff_vol,
                frac,
                boost_200,
                t,
            );

            let readout = row()
                .w(40.0)
                .justify_end()
                .child(
                    text(if s.muted {
                        "Muted".into()
                    } else {
                        format!("{eff_vol}%")
                    })
                    .key("insp-volume-readout")
                    .font(TextStyle::new(
                        11.5,
                        if eff_vol > 100 || s.muted {
                            600.0
                        } else {
                            500.0
                        },
                    ))
                    .color(pct_color),
                );

            let (mid_lbl, max_lbl) = if boost_200 {
                ("100%", "200%")
            } else {
                ("50%", "100%")
            };
            let ticks = row()
                .w_full()
                .pl(34.0)
                .pr(46.0)
                .justify_between()
                .items_center()
                .child(
                    row().w(34.0).child(
                        text("0%")
                            .font(TextStyle::new(10.0, 400.0))
                            .color(t.text_muted),
                    ),
                )
                .child(
                    text(mid_lbl)
                        .font(TextStyle::new(10.0, 500.0))
                        .color(t.text_secondary),
                )
                .child(
                    row().w(34.0).justify_end().child(
                        text(max_lbl)
                            .font(TextStyle::new(10.0, 400.0))
                            .color(if boost_200 { t.vol_red } else { t.text_muted }),
                    ),
                );

            col()
                .w_full()
                .gap(6.0)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .gap(6.0)
                        .child(mute_btn)
                        .child(cone)
                        .child(readout),
                )
                .child(ticks)
        }
    }
}

fn mute_button(
    key: &'static str,
    s: &AppState,
    box_size: f32,
    icon_size: f32,
    t: &VlcTokens,
) -> El {
    el().key(key)
        .role("button")
        .label(if s.muted || s.volume == 0 {
            "Unmute"
        } else {
            "Mute"
        })
        .focusable(true)
        .size(box_size, box_size)
        .center()
        .radius(t.r_sm)
        .hover(t.surface_hover)
        .press(t.surface_active)
        .cursor(Cursor::Pointer)
        .help("Mute / Unmute (M)")
        .on_press(|s: &mut AppState| s.toggle_mute(Some("M")))
        .child(
            icon(
                if s.muted || s.volume == 0 {
                    &icons::VOLUME_MUTE
                } else {
                    &icons::VOLUME
                },
                icon_size,
            )
            .color(if s.muted {
                t.danger
            } else {
                t.text_secondary
            }),
        )
}

fn volume_pct_color(muted: bool, eff_vol: i32, t: &VlcTokens) -> Color {
    if muted {
        t.danger
    } else if eff_vol == 0 {
        t.text_muted
    } else if eff_vol > 145 {
        t.vol_red
    } else if eff_vol > 100 {
        t.vol_yellow
    } else {
        t.text_secondary
    }
}

/// Builds the interactive GPU vector cone track (drag & scroll-wheel enabled).
#[allow(clippy::too_many_arguments)]
fn cone_slider_track(
    key: &'static str,
    vb_w: f32,
    cone_h: f32,
    flex_width: bool,
    eff_vol: i32,
    frac: f32,
    boost_200: bool,
    t: &VlcTokens,
) -> El {
    let max_label = if boost_200 { 200 } else { 100 };
    let hit_h = (cone_h + 8.0).max(24.0);
    let shape = build_cone_shape(vb_w, cone_h, frac, boost_200, t);

    let graphic = if flex_width {
        canvas(shape).w_full().h(cone_h)
    } else {
        canvas(shape).size(vb_w, cone_h)
    };

    let mut holder = el()
        .key(key)
        .role("slider")
        .label(format!("Volume {}%", eff_vol))
        .focusable(true)
        .h(hit_h)
        .center()
        .cursor(Cursor::Pointer)
        .help(format!(
            "Volume: {}% (drag or scroll up to {}%)",
            eff_vol, max_label
        ))
        .on_wheel(|s: &mut AppState, ev: WheelEvent, _| s.handle_wheel_volume(ev.dy))
        .on_drag(|s: &mut AppState, drag, _| {
            s.note_pointer_activity();
            let f = (drag.x / drag.w.max(1.0)).clamp(0.0, 1.0);
            let max_v = if s.settings.allow_volume_boost_200 {
                200.0
            } else {
                100.0
            };
            let target = (f * max_v).round() as i32;
            s.set_volume(target, None);
        })
        .child(graphic);

    if flex_width {
        holder = holder.grow(1.0).min_w(80.0);
    } else {
        holder = holder.w(vb_w);
    }
    holder
}

/// Constructs a smooth, continuous horizontal Figma-style rounded cone / trapezoid shape
/// with a recessed dark track, a horizontal green -> yellow -> orange -> red gradient fill
/// clipped cleanly to the exact cone silhouette, a subtle 100% unity notch, and a crisp border.
fn build_cone_shape(w: f32, h: f32, frac: f32, boost_200: bool, t: &VlcTokens) -> Shape {
    let pad = 1.0;
    let x0 = pad;
    let x1 = (w - pad).max(x0 + 4.0);
    let full_h = (h - 2.0 * pad).max(6.0);
    let tip_h = (full_h * 0.36).max(4.0);
    let cy = h * 0.5;

    let verts = [
        [x0, cy - tip_h * 0.5],  // top-left (narrow rounded tip)
        [x1, cy - full_h * 0.5], // top-right (wide rounded base)
        [x1, cy + full_h * 0.5], // bottom-right
        [x0, cy + tip_h * 0.5],  // bottom-left
    ];
    let r_tip = (tip_h * 0.32).clamp(1.4, 2.8);
    let r_base = (full_h * 0.22).clamp(2.2, 4.2);
    let outline = rounded_polygon_points(&verts, &[r_tip, r_base, r_base, r_tip], 6);

    let track_fill = if t.dark {
        Color::srgb(0x0D0D10)
    } else {
        Color::srgb(0xDCDCE4)
    };
    let border_col = if t.dark {
        Color::srgb(0x2F2F36)
    } else {
        Color::srgb(0xBDBDC8)
    };

    let mut shape = Shape::new()
        .view_box(w, h)
        .fill(outline.clone(), track_fill);

    // Smooth gradient fill clipped to [x0 .. fill_x] inside the exact rounded cone contour
    if frac > 0.002 {
        let fill_poly = if frac >= 0.995 {
            outline.clone()
        } else {
            let fill_x = x0 + frac * (x1 - x0);
            clip_polygon_max_x(&outline, fill_x)
        };

        if fill_poly.len() >= 3 {
            let gradient = if boost_200 {
                let mid_lime = if t.dark {
                    Color::srgb(0xA8D42A)
                } else {
                    Color::srgb(0x84B816)
                };
                let boost_orange = if t.dark {
                    Color::srgb(0xF97316)
                } else {
                    Color::srgb(0xEA580C)
                };
                ShapeGradient::linear(
                    [x0, cy],
                    [x1, cy],
                    [
                        (0.0, t.vol_green),
                        (0.46, mid_lime),
                        (0.62, t.vol_yellow),
                        (0.82, boost_orange),
                        (1.0, t.vol_red),
                    ],
                )
            } else {
                let bright_green = if t.dark {
                    Color::srgb(0xA3D929)
                } else {
                    Color::srgb(0x84CC16)
                };
                ShapeGradient::linear([x0, cy], [x1, cy], [(0.0, t.vol_green), (1.0, bright_green)])
            };
            shape = shape.fill_gradient(fill_poly, gradient);
        }
    }

    // Subtle 100% unity marker at the midpoint when 200% boost is enabled
    if boost_200 {
        let mid_x = (x0 + x1) * 0.5;
        let mid_half_h = (tip_h + full_h) * 0.25;
        let tick_col = if t.dark {
            Color::srgba(0xFFFFFF2E)
        } else {
            Color::srgba(0x00000024)
        };
        shape = shape.segment(
            [mid_x, cy - mid_half_h + 1.0],
            [mid_x, cy + mid_half_h - 1.0],
            1.0,
            LineCap::Butt,
            tick_col,
        );
    }

    // Crisp outer silhouette stroke on top of track & fill
    shape.stroke_with(outline, true, 1.0, LineCap::Round, border_col)
}

/// Samples a convex polygon with quadratic-Bezier tangent-rounded corners.
fn rounded_polygon_points(verts: &[[f32; 2]], radii: &[f32], arc_segs: usize) -> Vec<[f32; 2]> {
    let n = verts.len();
    let mut out = Vec::with_capacity(n * (arc_segs + 1));
    for i in 0..n {
        let prev = verts[(i + n - 1) % n];
        let curr = verts[i];
        let next = verts[(i + 1) % n];
        let r = radii.get(i).copied().unwrap_or(0.0).max(0.0);

        let v_in = [prev[0] - curr[0], prev[1] - curr[1]];
        let v_out = [next[0] - curr[0], next[1] - curr[1]];
        let len_in = (v_in[0] * v_in[0] + v_in[1] * v_in[1]).sqrt();
        let len_out = (v_out[0] * v_out[0] + v_out[1] * v_out[1]).sqrt();

        if r <= 0.01 || len_in <= 1e-4 || len_out <= 1e-4 {
            out.push(curr);
            continue;
        }

        let u_in = [v_in[0] / len_in, v_in[1] / len_in];
        let u_out = [v_out[0] / len_out, v_out[1] / len_out];
        let dot = (u_in[0] * u_out[0] + u_in[1] * u_out[1]).clamp(-0.999, 0.999);
        let half_angle = dot.acos() * 0.5;
        let tan_half = half_angle.tan().max(0.1);
        let d = (r / tan_half).min(len_in * 0.45).min(len_out * 0.45);

        let t_in = [curr[0] + u_in[0] * d, curr[1] + u_in[1] * d];
        let t_out = [curr[0] + u_out[0] * d, curr[1] + u_out[1] * d];

        for step in 0..=arc_segs {
            let u = step as f32 / arc_segs as f32;
            let inv = 1.0 - u;
            let x = inv * inv * t_in[0] + 2.0 * inv * u * curr[0] + u * u * t_out[0];
            let y = inv * inv * t_in[1] + 2.0 * inv * u * curr[1] + u * u * t_out[1];
            out.push([x, y]);
        }
    }
    out
}

/// Sutherland-Hodgman half-plane clip keeping the region `x <= max_x`.
fn clip_polygon_max_x(pts: &[[f32; 2]], max_x: f32) -> Vec<[f32; 2]> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(n + 2);
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        let a_in = a[0] <= max_x;
        let b_in = b[0] <= max_x;
        if a_in {
            out.push(a);
        }
        if a_in != b_in {
            let dx = b[0] - a[0];
            if dx.abs() > 1e-6 {
                let t = ((max_x - a[0]) / dx).clamp(0.0, 1.0);
                out.push([max_x, a[1] + t * (b[1] - a[1])]);
            }
        }
    }
    out
}
