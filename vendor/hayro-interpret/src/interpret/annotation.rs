//! Draws annotations that come without an appearance stream (Vedora Pro).
//!
//! PDF 2.0 asks every writer to add an appearance, but many files leave it to the viewer.

use crate::context::Context;
use crate::device::Device;
use crate::font::{Glyph, PositionedGlyph};
use crate::interpret::interpret;
use crate::interpret::text::{begin_glyph_run, show_glyph_run};
use crate::types::BlendMode;
use crate::util::RectExt;
use hayro_font::{FontGlyph, StandardFont, UNITS_PER_EM};
use hayro_syntax::content::TypedIter;
use hayro_syntax::object::{self, Array, Dict, Name, Object, Rect};
use hayro_syntax::page::Resources;
use kurbo::{Affine, Point, Vec2};
use std::fmt::Write;

/// How far the control points of a quarter circle are from its ends.
const CIRCLE: f64 = 0.552_284_749_8;

/// Draw the annotation if its type has a look that follows from its dictionary.
pub(crate) fn draw_without_appearance<'a>(
    annot: &Dict<'a>,
    resources: &Resources<'a>,
    context: &mut Context<'a>,
    device: &mut impl Device<'a>,
) -> Option<()> {
    let subtype = annot.get::<Name<'_>>(&b"Subtype"[..])?;
    let subtype = subtype.as_str();
    let content = match subtype {
        "Square" | "Circle" => closed_shape(annot, subtype == "Circle")?,
        "Line" => line(annot)?,
        "Polygon" | "PolyLine" => polyline(annot, subtype == "Polygon")?,
        "Ink" => ink(annot)?,
        "Highlight" => highlight(annot)?,
        "Underline" | "StrikeOut" | "Squiggly" => text_line(annot, subtype)?,
        "FreeText" => free_text_box(annot)?,
        _ => return None,
    };

    context.save_state();
    let alpha = annot.get::<f32>(&b"CA"[..]).unwrap_or(1.0).clamp(0.0, 1.0);
    context.stroke_paint_mut().alpha = alpha;
    context.fill_paint_mut().alpha = alpha;
    if subtype == "Highlight" {
        // The text below stays readable.
        context.compositing_mut().blend_mode = BlendMode::Multiply;
    }

    interpret(TypedIter::new(content.as_bytes()), resources, context, device);

    if subtype == "FreeText" {
        free_text(annot, context, device);
    }
    context.restore_state(device);

    Some(())
}

/// The operands of a color, or `None` for a transparent one.
fn color(annot: &Dict<'_>, key: &[u8], operators: [&str; 3]) -> Option<String> {
    let components: Vec<f32> = annot.get::<Array<'_>>(key)?.iter::<f32>().collect();
    let operator = match components.len() {
        1 => operators[0],
        3 => operators[1],
        4 => operators[2],
        _ => return None,
    };

    let mut out = String::new();
    for component in components {
        let _ = write!(out, "{component} ");
    }
    out.push_str(operator);
    out.push('\n');

    Some(out)
}

fn stroke_color(annot: &Dict<'_>) -> Option<String> {
    if annot.contains_key(&b"C"[..]) {
        color(annot, b"C", ["G", "RG", "K"])
    } else {
        Some("0 G\n".into())
    }
}

/// The line width, and the operators that set the width and the dashes.
fn border(annot: &Dict<'_>) -> (f64, String) {
    let mut width = 1.0;
    let mut dashes = None;

    if let Some(style) = annot.get::<Dict<'_>>(&b"BS"[..]) {
        width = style.get::<f32>(&b"W"[..]).unwrap_or(1.0);
        if style
            .get::<Name<'_>>(&b"S"[..])
            .is_some_and(|s| s.as_str() == "D")
        {
            dashes = Some(
                style
                    .get::<Array<'_>>(&b"D"[..])
                    .map_or_else(|| vec![3.0], |d| d.iter::<f32>().collect()),
            );
        }
    } else if let Some(border) = annot.get::<Array<'_>>(&b"Border"[..]) {
        let parts: Vec<Object<'_>> = border.iter::<Object<'_>>().collect();
        if let Some(Object::Number(w)) = parts.get(2) {
            width = w.as_f32();
        }
        if let Some(Object::Array(d)) = parts.get(3) {
            dashes = Some(d.iter::<f32>().collect::<Vec<_>>());
        }
    }

    let width = f64::from(width.max(0.0));
    let mut out = format!("{width} w\n");
    if let Some(dashes) = dashes
        && dashes.iter().all(|d| *d >= 0.0)
        && dashes.iter().any(|d| *d > 0.0)
    {
        out.push('[');
        for dash in dashes {
            let _ = write!(out, "{dash} ");
        }
        out.push_str("] 0 d\n");
    }

    (width, out)
}

/// The rectangle of the annotation without the space that `RD` keeps free around the shape.
fn inner_rect(annot: &Dict<'_>) -> Option<kurbo::Rect> {
    let rect = annot.get::<Rect>(&b"Rect"[..])?.to_kurbo().abs();
    let Some([left, top, right, bottom]) = annot.get::<[f32; 4]>(&b"RD"[..]) else {
        return Some(rect);
    };
    let inner = kurbo::Rect::new(
        rect.x0 + f64::from(left),
        rect.y0 + f64::from(bottom),
        rect.x1 - f64::from(right),
        rect.y1 - f64::from(top),
    );

    Some(if inner.x0 < inner.x1 && inner.y0 < inner.y1 {
        inner
    } else {
        rect
    })
}

fn move_to(out: &mut String, point: Point) {
    let _ = writeln!(out, "{} {} m", point.x, point.y);
}

fn line_to(out: &mut String, point: Point) {
    let _ = writeln!(out, "{} {} l", point.x, point.y);
}

fn curve_to(out: &mut String, a: Point, b: Point, end: Point) {
    let _ = writeln!(
        out,
        "{} {} {} {} {} {} c",
        a.x, a.y, b.x, b.y, end.x, end.y
    );
}

fn closed_shape(annot: &Dict<'_>, ellipse: bool) -> Option<String> {
    let (width, border) = border(annot);
    let stroke = stroke_color(annot).filter(|_| width > 0.0);
    let fill = color(annot, b"IC", ["g", "rg", "k"]);
    let paint = paint_operator(stroke.is_some(), fill.is_some())?;

    // The line lies inside of the rectangle.
    let rect = inner_rect(annot)?;
    let inset = (width / 2.0).min(rect.width() / 2.0).min(rect.height() / 2.0);
    let rect = rect.inset(-inset);

    let mut out = border;
    out.push_str(&stroke.unwrap_or_default());
    out.push_str(&fill.unwrap_or_default());

    if ellipse {
        let center = rect.center();
        let (rx, ry) = (rect.width() / 2.0, rect.height() / 2.0);
        let at = |x: f64, y: f64| Point::new(center.x + x * rx, center.y + y * ry);
        move_to(&mut out, at(1.0, 0.0));
        curve_to(&mut out, at(1.0, CIRCLE), at(CIRCLE, 1.0), at(0.0, 1.0));
        curve_to(&mut out, at(-CIRCLE, 1.0), at(-1.0, CIRCLE), at(-1.0, 0.0));
        curve_to(&mut out, at(-1.0, -CIRCLE), at(-CIRCLE, -1.0), at(0.0, -1.0));
        curve_to(&mut out, at(CIRCLE, -1.0), at(1.0, -CIRCLE), at(1.0, 0.0));
        out.push_str("h\n");
    } else {
        let _ = writeln!(
            out,
            "{} {} {} {} re",
            rect.x0,
            rect.y0,
            rect.width(),
            rect.height()
        );
    }
    out.push_str(paint);

    Some(out)
}

fn paint_operator(stroke: bool, fill: bool) -> Option<&'static str> {
    match (stroke, fill) {
        (true, true) => Some("B\n"),
        (true, false) => Some("S\n"),
        (false, true) => Some("f\n"),
        (false, false) => None,
    }
}

fn points(array: &Array<'_>) -> Vec<Point> {
    let numbers: Vec<f64> = array.iter::<f32>().map(f64::from).collect();
    numbers
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[x, y]| Point::new(*x, *y))
        .collect()
}

fn line(annot: &Dict<'_>) -> Option<String> {
    let ends = points(&annot.get::<Array<'_>>(&b"L"[..])?);
    let [start, end] = ends[..] else {
        return None;
    };

    open_line(annot, &[start, end])
}

fn polyline(annot: &Dict<'_>, closed: bool) -> Option<String> {
    let corners = points(&annot.get::<Array<'_>>(&b"Vertices"[..])?);
    if corners.len() < 2 {
        return None;
    }
    if !closed {
        return open_line(annot, &corners);
    }

    let (width, border) = border(annot);
    let stroke = stroke_color(annot).filter(|_| width > 0.0);
    let fill = color(annot, b"IC", ["g", "rg", "k"]);
    let paint = paint_operator(stroke.is_some(), fill.is_some())?;

    let mut out = border;
    out.push_str(&stroke.unwrap_or_default());
    out.push_str(&fill.unwrap_or_default());
    path(&mut out, &corners);
    out.push_str("h\n");
    out.push_str(paint);

    Some(out)
}

fn path(out: &mut String, corners: &[Point]) {
    for (index, point) in corners.iter().enumerate() {
        if index == 0 {
            move_to(out, *point);
        } else {
            line_to(out, *point);
        }
    }
}

/// A line that isn't closed, with arrows at its ends if the annotation has them.
fn open_line(annot: &Dict<'_>, corners: &[Point]) -> Option<String> {
    let (width, mut out) = border(annot);
    if width == 0.0 {
        return None;
    }
    out.push_str(&stroke_color(annot)?);
    let fill = color(annot, b"IC", ["g", "rg", "k"]);
    path(&mut out, corners);
    out.push_str("S\n[] 0 d\n");
    out.push_str(fill.as_deref().unwrap_or_default());

    let styles: Vec<String> = annot
        .get::<Array<'_>>(&b"LE"[..])
        .map(|a| a.iter::<Name<'_>>().map(|n| n.as_str().into()).collect())
        .unwrap_or_default();
    let last = corners.len() - 1;
    for (style, tip, from) in [
        (styles.first(), corners[0], corners[1]),
        (styles.get(1), corners[last], corners[last - 1]),
    ] {
        let closed = match style.map(String::as_str) {
            Some("OpenArrow") => false,
            Some("ClosedArrow") => true,
            _ => continue,
        };
        let direction = from - tip;
        if direction.hypot() == 0.0 {
            continue;
        }
        let back = direction.normalize() * (width * 9.0).max(6.0);
        let side = Vec2::new(-back.y, back.x) * 0.5;
        path(&mut out, &[tip + back + side, tip, tip + back - side]);
        out.push_str(match (closed, fill.is_some()) {
            (true, true) => "b\n",
            (true, false) => "s\n",
            (false, _) => "S\n",
        });
    }

    Some(out)
}

fn ink(annot: &Dict<'_>) -> Option<String> {
    let (width, border) = border(annot);
    if width == 0.0 {
        return None;
    }
    let mut out = border;
    out.push_str("1 J 1 j\n");
    out.push_str(&stroke_color(annot)?);

    for stroke in annot
        .get::<Array<'_>>(&b"InkList"[..])?
        .iter::<Array<'_>>()
    {
        let mut points = points(&stroke);
        if points.len() == 1 {
            // A dot.
            points.push(points[0]);
        }
        path(&mut out, &points);
        out.push_str("S\n");
    }

    Some(out)
}

/// The corners of the marked text: top left, top right, bottom left, bottom right.
fn quads(annot: &Dict<'_>) -> Vec<[Point; 4]> {
    let quads = annot
        .get::<Array<'_>>(&b"QuadPoints"[..])
        .map(|a| points(&a).as_chunks::<4>().0.to_vec())
        .unwrap_or_default();
    if !quads.is_empty() {
        return quads;
    }

    annot
        .get::<Rect>(&b"Rect"[..])
        .map(|rect| {
            let r = rect.to_kurbo().abs();
            vec![[
                Point::new(r.x0, r.y1),
                Point::new(r.x1, r.y1),
                Point::new(r.x0, r.y0),
                Point::new(r.x1, r.y0),
            ]]
        })
        .unwrap_or_default()
}

fn highlight(annot: &Dict<'_>) -> Option<String> {
    let mut out = if annot.contains_key(&b"C"[..]) {
        color(annot, b"C", ["g", "rg", "k"])?
    } else {
        "1 1 0 rg\n".into()
    };
    for [top_left, top_right, bottom_left, bottom_right] in quads(annot) {
        path(&mut out, &[top_left, top_right, bottom_right, bottom_left]);
        out.push_str("h f\n");
    }

    Some(out)
}

fn text_line(annot: &Dict<'_>, subtype: &str) -> Option<String> {
    let mut out = stroke_color(annot)?;
    for [top_left, top_right, bottom_left, bottom_right] in quads(annot) {
        let up = top_left - bottom_left;
        let height = up.hypot();
        let _ = writeln!(out, "{} w", (height / 16.0).max(0.5));
        match subtype {
            "StrikeOut" => path(
                &mut out,
                &[bottom_left.midpoint(top_left), bottom_right.midpoint(top_right)],
            ),
            "Squiggly" => {
                let along = bottom_right - bottom_left;
                let step = (height / 8.0).max(1.0);
                let count = (along.hypot() / step).clamp(1.0, 2000.0) as usize;
                let zigzag: Vec<Point> = (0..=count)
                    .map(|i| {
                        let lift = if i % 2 == 0 { 0.03 } else { 0.13 };
                        bottom_left + along * (i as f64 / count as f64) + up * lift
                    })
                    .collect();
                path(&mut out, &zigzag);
            }
            _ => path(
                &mut out,
                &[bottom_left + up * 0.08, bottom_right + (top_right - bottom_right) * 0.08],
            ),
        }
        out.push_str("S\n");
    }

    Some(out)
}

/// The size and the color operator of the default appearance string.
fn default_appearance(annot: &Dict<'_>) -> (f32, String) {
    let text = annot
        .get::<object::String<'_>>(&b"DA"[..])
        .map(|s| String::from_utf8_lossy(s.as_bytes()).into_owned())
        .unwrap_or_default();
    let tokens: Vec<&str> = text.split_ascii_whitespace().collect();
    let mut size = 0.0;
    let mut color = "0 g\n".to_owned();

    for (index, token) in tokens.iter().enumerate() {
        let count = match *token {
            "Tf" | "g" => 1,
            "rg" => 3,
            "k" => 4,
            _ => continue,
        };
        let operands: Vec<f32> = tokens[index.saturating_sub(count)..index]
            .iter()
            .filter_map(|t| t.parse().ok())
            .collect();
        if operands.len() != count {
            continue;
        }
        if *token == "Tf" {
            size = operands[0].abs();
        } else {
            color.clear();
            for operand in operands {
                let _ = write!(color, "{operand} ");
            }
            color.push_str(token);
            color.push('\n');
        }
    }

    (if size > 0.0 { size } else { 12.0 }, color)
}

/// The background and the frame of a text box. The text follows in [`free_text`].
fn free_text_box(annot: &Dict<'_>) -> Option<String> {
    let rect = inner_rect(annot)?;
    let background = color(annot, b"C", ["g", "rg", "k"]);
    // Without a border entry, viewers don't draw a frame.
    let has_border = annot.contains_key(&b"BS"[..]) || annot.contains_key(&b"Border"[..]);
    let (width, border) = border(annot);
    let has_border = has_border && width > 0.0;

    let mut out = String::new();
    if let Some(paint) = paint_operator(has_border, background.is_some()) {
        let rect = rect.inset(-(width / 2.0).min(rect.width() / 2.0).min(rect.height() / 2.0));
        out.push_str(&border);
        out.push_str(&background.unwrap_or_default());
        let _ = writeln!(
            out,
            "{} {} {} {} re",
            rect.x0,
            rect.y0,
            rect.width(),
            rect.height()
        );
        out.push_str(paint);
    }

    Some(out)
}

fn text_string(bytes: &[u8]) -> String {
    let utf16 = |to_unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes[2..].as_chunks::<2>().0.iter().map(|b| to_unit(*b)).collect();
        String::from_utf16_lossy(&units)
    };

    match bytes {
        [0xFE, 0xFF, ..] => utf16(u16::from_be_bytes),
        [0xFF, 0xFE, ..] => utf16(u16::from_le_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => bytes.iter().map(|b| char::from(*b)).collect(),
    }
}

fn free_text<'a>(
    annot: &Dict<'a>,
    context: &mut Context<'a>,
    device: &mut impl Device<'a>,
) -> Option<()> {
    let contents = annot.get::<object::String<'_>>(&b"Contents"[..])?;
    let text = text_string(contents.as_bytes());
    let (size, color) = default_appearance(annot);
    let align = annot.get::<i32>(&b"Q"[..]).unwrap_or(0);
    let rect = inner_rect(annot)?;
    let (border_width, _) = border(annot);
    let padding = (border_width + 1.0).min(rect.width() / 8.0);
    let available = (rect.width() - 2.0 * padding) as f32 / size * UNITS_PER_EM;

    let mut lines: Vec<(Vec<(Option<FontGlyph<'a>>, f32)>, f32)> = vec![];
    for paragraph in text.replace("\r\n", "\n").split(['\n', '\r']).take(1000) {
        let mut line = vec![];
        let mut width = 0.0;
        let mut last_space = None;

        for character in paragraph.chars().take(10_000) {
            let glyph = context
                .interpreter_cache
                .font_cache
                .character_glyph(
                    character,
                    StandardFont::Helvetica,
                    &context.settings.font_resolver,
                );
            let (glyph, advance) = match glyph {
                Some((glyph, advance)) => (Some(glyph), advance),
                None => (None, 278.0),
            };
            if width + advance > available && !line.is_empty() && !character.is_whitespace() {
                let split = last_space.take().unwrap_or(line.len());
                let rest: Vec<_> = line.split_off(split);
                let rest_width = rest.iter().map(|(_, w)| w).sum::<f32>();
                lines.push((std::mem::replace(&mut line, rest), width - rest_width));
                width = rest_width;
            }
            line.push((glyph, advance));
            width += advance;
            if character.is_whitespace() {
                last_space = Some(line.len());
            }
        }
        lines.push((line, width));
    }

    context.save_state();
    // Only sets the color, without the state that `interpret` keeps for itself.
    let components: Vec<f32> = color
        .split_ascii_whitespace()
        .filter_map(|c| c.parse().ok())
        .collect();
    let paint = context.fill_paint_mut();
    paint.pattern = None;
    paint.color_space = match components.len() {
        1 => crate::color::ColorSpace::device_gray(),
        3 => crate::color::ColorSpace::device_rgb(),
        _ => crate::color::ColorSpace::device_cmyk(),
    };
    paint.color = components.into_iter().collect();

    begin_glyph_run(context);
    let scale = f64::from(size / UNITS_PER_EM);
    let line_height = f64::from(size) * 1.2;
    let mut y = rect.y1 - padding - f64::from(size) * 0.9;
    for (line, width) in lines {
        let free = (rect.width() - 2.0 * padding - f64::from(width) * scale).max(0.0);
        let mut x = rect.x0
            + padding
            + match align {
                1 => free / 2.0,
                2 => free,
                _ => 0.0,
            };
        for (glyph, advance) in line {
            if let Some(FontGlyph::Outline(glyph)) = glyph {
                context.glyph_scratch.push(PositionedGlyph {
                    glyph: Glyph::Outline(glyph),
                    transform: Affine::translate((x, y)) * Affine::scale(scale),
                });
            }
            x += f64::from(advance) * scale;
        }
        y -= line_height;
        if y < rect.y0 - f64::from(size) * 0.3 {
            break;
        }
    }
    show_glyph_run(context, device);
    context.restore_state(device);

    Some(())
}
