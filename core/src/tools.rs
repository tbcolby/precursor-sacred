//! What draws: a compass, a ruler with a pencil, or a pencil alone. Light round
//! the edge, so that they can be seen on top of the lines.

use precursor_appkit_core::fixed::isqrt;

use crate::figures::{Pt, Stroke};
use crate::raster::{Raster, SUB};

fn long(d: Pt) -> i32 { (isqrt((d.0 as i64 * d.0 as i64 + d.1 as i64 * d.1 as i64) as u64) as i32).max(1) }

/// A bar from `a` to `b`, `wa` wide at one end and `wb` at the other.
fn bar(out: &mut Raster, a: Pt, b: Pt, (wa, wb): (i32, i32), dark: bool) {
    let d = (b.0 - a.0, b.1 - a.1);
    let l = long(d);
    let side = |p: Pt, w: i32| (p.0 - d.1 * w / 2 / l, p.1 + d.0 * w / 2 / l);
    out.patch([side(a, wa), side(b, wb), side(b, -wb), side(a, -wa)], dark);
}

fn pencil(at: Pt, out: &mut Raster) {
    let on = |v: i32| (at.0 + v * SUB * 5 / 8, at.1 - v * SUB * 3 / 4);
    for (more, dark) in [(48, false), (0, true)] {
        bar(out, on(0), on(9), (16 + more, 110 + more), dark);
        bar(out, on(9), on(52), (110 + more, 110 + more), dark);
    }
    bar(out, on(3), on(9), (20, 70), false);
    bar(out, on(12), on(46), (26, 26), false);
}

fn compass(needle: Pt, pen: Pt, out: &mut Raster) {
    let half = long((pen.0 - needle.0, pen.1 - needle.1)) / 2;
    // The legs are as long as they are; opened further the hinge comes down.
    let leg = (118 * SUB).max(half * 9 / 8);
    let up = isqrt((leg as i64 * leg as i64 - half as i64 * half as i64) as u64) as i32;
    let hinge = ((needle.0 + pen.0) / 2, (needle.1 + pen.1) / 2 - up * 4 / 5);
    let top = (hinge.0, hinge.1 - 20 * SUB);
    for (more, dark) in [(48, false), (0, true)] {
        bar(out, hinge, needle, (110 + more, 14 + more), dark);
        bar(out, hinge, pen, (110 + more, 24 + more), dark);
        bar(out, hinge, top, (70 + more, 70 + more), dark);
        let (l, r) = ((hinge.0 - 7 * SUB - more / 2, hinge.1), (hinge.0 + 7 * SUB + more / 2, hinge.1));
        bar(out, l, r, (14 * SUB + more, 14 * SUB + more), dark);
    }
    bar(out, (hinge.0 - 40, hinge.1), (hinge.0 + 40, hinge.1), (80, 80), false);
}

fn ruler(a: Pt, b: Pt, at: Pt, out: &mut Raster) {
    let d = (b.0 - a.0, b.1 - a.1);
    let l = long(d);
    let along = |p: Pt, v: i32| (p.0 + d.0 * v / l, p.1 + d.1 * v / l);
    // Below the line, or to the left of one that stands up: the pencil comes from the right above.
    let s = if d.0 > 0 || (d.0 == 0 && d.1 < 0) { 1 } else { -1 };
    let off = |p: Pt, v: i32| (p.0 - s * d.1 * v / l, p.1 + s * d.0 * v / l);
    let (from, to) = (along(a, -24 * SUB), along(b, 24 * SUB));
    let wide = 22 * SUB;
    let mid = SUB + wide / 2;
    bar(out, off(from, mid), off(to, mid), (wide, wide), true);
    bar(out, off(along(from, SUB), mid), off(along(to, -SUB), mid), (wide - 2 * SUB, wide - 2 * SUB), false);
    let whole = l + 48 * SUB;
    for k in 1..whole / (8 * SUB) {
        let p = along(from, k * 8 * SUB);
        out.line(off(p, SUB), off(p, if k % 5 == 0 { 10 * SUB } else { 5 * SUB }), true);
    }
    pencil(at, out);
}

/// Draw what holds the pen at `at` in the middle of `stroke`.
pub fn draw(stroke: &Stroke, at: Pt, out: &mut Raster) {
    match stroke {
        Stroke::Arc(c, ..) => compass(*c, at, out),
        Stroke::Line(a, b) => ruler(*a, *b, at, out),
        Stroke::Free(_) => pencil(at, out),
    }
}
