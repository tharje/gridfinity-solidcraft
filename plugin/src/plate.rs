//! Baseplates, built so they stay quick in a plugin run.
//!
//! In a plugin run SolidCraft spends time after every command in proportion to how big the
//! bodies it changed are (a command on a 6 x 6 plate costs 8 to 10 s, on a single row well under
//! one), and the whole run must finish in 30 s. So a plate is built from small bodies: one cell,
//! copied into a row; the row gets what every row has (filler at its ends, the tabs and sockets
//! of the seams across X); the row is copied for every row; the first and last rows get what only
//! they have (filler, rounded corners, the tabs and sockets of the seams across Y); and only then
//! are the rows joined, once.

use crate::geometry::{
    block_holes, block_rrects, circle, cmd, extrude, pattern, r4, sketch, Block, Op, HALF_PITCH,
    PITCH, PLATE_PROFILE, PLATE_R, PLATE_RIM, PLATE_SCREW_D, PLATE_SCREW_HEAD_D,
};
use serde_json::{json, Value};

/// How far a tab reaches into the neighbour, from the seam (mm). The wall beside a seam is
/// 2.15 mm wide half-way up the pocket, so tab plus clearance stays inside it.
pub const TAB_DEPTH: f64 = 1.8;
/// Half-width of a tab at the seam and at its far end: the far end is wider, so it locks.
pub const TAB_NECK: f64 = 3.0;
pub const TAB_HEAD: f64 = 4.5;
/// Gap left around a tab in the socket it fits into (mm, each side and at its end), and above
/// it, so the piece with the sockets still sits flat. The side gap is the piece's `fit`, this by
/// default; at most MAX_FIT, so tab and gap stay inside the 2.15 mm wall.
pub const CLEARANCE: f64 = 0.15;
pub const MAX_FIT: f64 = 0.3;
pub const CLEARANCE_TOP: f64 = 0.15;
/// Tabs and sockets lean in towards the top, so a tab that comes down a little off finds its
/// socket by itself instead of bending the socket's edge (an open frame's thin edges bent and
/// then wouldn't go in at all), and the gap round it stays the same all the way up. They lean
/// in this far over a tab's height (mm): 15° on an open frame's tab, less on a taller one, so a
/// tall tab keeps its width.
pub const LEAD_IN: f64 = 0.67;
/// How far back from the seam a tab and its socket start (mm): more than they lean in, or the
/// lean would carry the tab's back edge past the seam.
pub const LEAN_BACK: f64 = 1.0;

/// A tab (`grow` 0) or its socket, leaning in and starting `LEAN_BACK` behind the seam.
fn joint_shape(axis: usize, s: f64, c: f64, grow: f64) -> Vec<[f64; 2]> {
    dovetail_from(axis, s, c, grow, s - LEAN_BACK)
}

/// The taper (degrees, for the extrude) of a tab `tab_h` high and its socket.
pub fn lean(tab_h: f64) -> f64 {
    -r4((LEAD_IN / tab_h).atan().to_degrees())
}

/// Height of a baseplate: an open frame is just the pocket profile high (the pockets end at its
/// underside); a solid one keeps a floor, thicker with magnet or screw holes. With both, the
/// countersink sits under the magnet hole with 0.6 mm between them for the magnet to rest on.
pub fn plate_height(open: bool, magnets: bool, screws: bool, magnet_depth: f64) -> f64 {
    let (a, m, c) = PLATE_PROFILE;
    let depth = a + m + c;
    if open {
        return depth - PLATE_RIM;
    }
    depth + match (magnets, screws) {
        (true, true) => magnet_depth + SCREW_SINK + 0.6,
        (false, false) => 0.35,
        _ => magnet_depth + 0.6,
    }
}

/// Depth of a screw hole's 90° countersink.
pub const SCREW_SINK: f64 = (PLATE_SCREW_HEAD_D - PLATE_SCREW_D) / 2.0;

/// Screw holes under `cells` of the body or bodies `targets`: an M3 clearance hole from the
/// underside up through the floor (which is `floor` high), then its countersink.
fn screw_holes(out: &mut Vec<Value>, name: &str, cells: Block, grid_origin: [f64; 2], floor: f64, targets: Value) {
    let hole = format!("{name} Screws");
    sketch(out, 0.0, &hole, block_holes(cells, grid_origin, PLATE_SCREW_D));
    let mut e = extrude(&hole, floor + 0.1, Op::Cut(""), None, "positive");
    e["params"]["targets"] = targets.clone();
    out.push(e);
    // the cone runs on a little into the hole, so it doesn't end on the hole's edge
    let sink = format!("{name} Screw countersinks");
    sketch(out, 0.0, &sink, block_holes(cells, grid_origin, PLATE_SCREW_HEAD_D));
    let mut e = extrude(&sink, SCREW_SINK + 0.1, Op::Cut(""), Some(-45.0), "positive");
    e["params"]["targets"] = targets;
    out.push(e);
}

/// Tabs and sockets reach only as high as the straight part of the wall between pockets, so a
/// tab never shows in the pocket's top chamfer. The socket is a little taller and closed above:
/// the piece with the sockets goes on from above.
pub fn tab_height(h: f64) -> f64 {
    let (_, _, c) = PLATE_PROFILE;
    h - c + PLATE_RIM
}

/// Points of a dovetail tab (or, with `grow`, its socket) on a seam at `s` along `axis`
/// (0: a seam across X, the tab reaching +X; 1: across Y, reaching +Y), centred at `c`.
pub fn dovetail(axis: usize, s: f64, c: f64, grow: f64) -> Vec<[f64; 2]> {
    // a tab starts 0.5 mm back inside the piece it belongs to, so it joins solidly; a socket
    // starts at the seam, so cutting it leaves the other piece alone
    dovetail_from(axis, s, c, grow, if grow > 0.0 { s } else { s - 0.5 })
}

/// A dovetail as `dovetail` makes it, starting at `u0` on the side of the seam the tab comes
/// from. A leaning tab and socket start further back (`LEAN_BACK`): the lean moves that end
/// towards the seam as well, and it must stay past it all the way up.
pub fn dovetail_from(axis: usize, s: f64, c: f64, grow: f64, u0: f64) -> Vec<[f64; 2]> {
    let slope = (TAB_HEAD - TAB_NECK) / TAB_DEPTH;
    let widen = grow * (1.0 + slope * slope).sqrt();
    let u1 = s + TAB_DEPTH + grow;
    let half = |u: f64| TAB_NECK + slope * (u - s) + widen;
    let pts = [[u0, c - half(u0)], [u1, c - half(u1)], [u1, c + half(u1)], [u0, c + half(u0)]];
    pts.iter().map(|&[u, v]| if axis == 0 { [r4(u), r4(v)] } else { [r4(v), r4(u)] }).collect()
}

fn polygon(pts: &[[f64; 2]]) -> Value {
    cmd("sketch.line", json!({"points": pts, "closed": true}))
}

/// One baseplate piece. Coordinates are where the piece is built.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub name: String,
    /// Its cells: corner of the first, counts and size.
    pub cells: Block,
    pub h: f64,
    pub open: bool,
    /// Skeletonized (as gridfinity-rebuilt's plates): under each pocket the floor is cut away in
    /// a cross, leaving a pad round each magnet and screw hole, to save filament.
    pub skeleton: bool,
    /// Magnet holes and screw holes (in the same spots), and the corner of the grid they line
    /// up with.
    pub magnets: bool,
    /// Magnet hole diameter and depth (mm).
    pub magnet: [f64; 2],
    pub screws: bool,
    pub grid_origin: [f64; 2],
    /// Filler beside the cells: left, right, front, back (mm).
    pub filler: [f64; 4],
    /// Half cells in the filler where they fit (see `half_columns`), the rest solid.
    pub half_cells: bool,
    /// Rounded corners: front left, front right, back right, back left.
    pub round: [bool; 4],
    /// Tabs on the right and back seams, sockets on the left and front ones.
    pub tabs: [bool; 2],
    pub sockets: [bool; 2],
    /// Gap round a tab in its socket (mm, each side and at its end; CLEARANCE by default).
    pub fit: f64,
    /// Make the first cell (else a body of this name already holds it, see `first_cell`).
    pub make_cell: bool,
    /// Rectangles cut out of the piece at the end ([x0, y0, x1, y1]): the cells left out.
    pub cuts: Vec<[f64; 4]>,
    /// Round the corners the cuts leave, as the plate's own corners are (a base plate's; a
    /// drawer plate fits its drawer up to the walls instead).
    pub round_cuts: bool,
}

/// The half cells strips are copied from, one of each size (21 x 42 beside the cells, 42 x 21
/// in front of and behind them, 21 x 21 in the corners): each made once where it is first used
/// and moved into its last use (a copy is one command, a made half cell four). A plan is made
/// twice: first `counting`, to learn how often each is used.
pub struct Seeds {
    base: String,
    counting: bool,
    list: Vec<SeedCell>,
}

struct SeedCell {
    size: [f64; 2],
    at: Option<[f64; 2]>,
    /// Uses still to come.
    left: u32,
}

impl Seeds {
    pub fn counting(base: &str) -> Seeds {
        Seeds { base: base.to_string(), counting: true, list: Vec::new() }
    }

    /// After the counting pass: ready to make the half cells.
    pub fn ready(mut self) -> Seeds {
        self.counting = false;
        self
    }

    /// A half cell of `size` at `corner` as body `name` (or the seed itself, at its last use);
    /// returns the body's name.
    fn place(&mut self, out: &mut Vec<Value>, p: &Piece, corner: [f64; 2], size: [f64; 2], name: &str) -> String {
        let i = match self.list.iter().position(|c| c.size == size) {
            Some(i) => i,
            None => {
                self.list.push(SeedCell { size, at: None, left: 0 });
                self.list.len() - 1
            }
        };
        if self.counting {
            self.list[i].left += 1;
            return name.to_string();
        }
        let seed = format!("{} Half cell {}x{}", self.base, size[0], size[1]);
        let cell = &mut self.list[i];
        let at = *cell.at.get_or_insert_with(|| {
            out.push(cmd("solid.box", json!({"corner": [r4(corner[0]), r4(corner[1]), 0.0], "length": r4(size[0]),
                "width": r4(size[1]), "height": r4(p.h), "operation": "new", "body_name": seed})));
            half_pockets(out, &seed, &seed, p, Block { corner, nx: 1, ny: 1, pitch: size });
            corner
        });
        cell.left = cell.left.saturating_sub(1);
        let shift = [r4(corner[0] - at[0]), r4(corner[1] - at[1]), 0.0];
        if cell.left == 0 {
            if shift != [0.0; 3] {
                out.push(cmd("solid.move", json!({"bodies": [seed], "translate": shift})));
            }
            return seed;
        }
        out.push(cmd("solid.move", json!({"bodies": [seed], "copy": true, "body_name": name, "translate": shift})));
        name.to_string()
    }
}

/// Commands for one piece; see the module comment for the order.
pub fn piece_commands(out: &mut Vec<Value>, p: &Piece) {
    let mut seeds = Seeds::counting(&p.name);
    piece_commands_seeded(&mut Vec::new(), p, &mut seeds);
    piece_commands_seeded(out, p, &mut seeds.ready());
}

/// `piece_commands`, with half cells copied from `seeds`.
pub fn piece_commands_seeded(out: &mut Vec<Value>, p: &Piece, seeds: &mut Seeds) {
    let b = p.name.as_str();
    let n = |s: &str| format!("{b} {s}");
    let Block { corner: [x0, y0], nx, ny, pitch: [px, py] } = p.cells;
    let [fl, fr, ff, fb] = p.filler;
    let h = p.h;
    let half = px == crate::geometry::HALF_PITCH || py == crate::geometry::HALF_PITCH;

    if p.make_cell {
        first_cell(out, p);
    }
    // the first row
    if nx > 1 {
        out.push(cmd("solid.pattern.rectangular", json!({"bodies": [b], "dir1": [1, 0, 0], "count1": nx, "spacing1": r4(px)})));
        out.push(cmd("solid.combine", json!({"target": b, "tools": ["@created"], "operation": "join"})));
    }
    // what every row has: filler at its ends, the seams across X
    let x1 = x0 + px * nx as f64;
    let k = |f: f64| half_columns(p, f);
    let (kl, kr, kf, kb) = (k(fl), k(fr), k(ff), k(fb));
    let hp = HALF_PITCH;
    // half cells in the side filler sit next to the cells, as long as they are
    let sides = [
        (fl, x0 - fl, Block { corner: [x0 - hp * kl as f64, y0], nx: kl, ny: 1, pitch: [hp, py] }, "left"),
        (fr, x1, Block { corner: [x1, y0], nx: kr, ny: 1, pitch: [hp, py] }, "right"),
    ];
    let mut strips = Vec::new();
    for (f, x, cells, side) in sides {
        if f > 1e-6 && cells.nx > 0 {
            strips.push(json!(half_strip(out, p, seeds, [x, y0, f, py], &[cells], &n(&format!("Half cells {side}")))));
        } else if f > 1e-6 {
            out.push(cmd("solid.box", json!({"corner": [r4(x), r4(y0), 0.0], "length": r4(f), "width": r4(py), "height": r4(h),
                "operation": "join", "targets": [b]})));
        }
    }
    if !strips.is_empty() {
        out.push(cmd("solid.combine", json!({"target": b, "tools": strips, "operation": "join"})));
    }
    let tab_h = tab_height(h);
    let (gap, lean) = (p.fit, Some(lean(tab_h)));
    let row_c = y0 + py / 2.0;
    if p.sockets[0] {
        sketch(out, 0.0, &n("Sockets X"), vec![polygon(&joint_shape(0, x0 - fl, row_c, gap))]);
        out.push(extrude(&n("Sockets X"), tab_h + CLEARANCE_TOP, Op::Cut(b), lean, ""));
    }
    if p.tabs[0] {
        sketch(out, 0.0, &n("Tabs X"), vec![polygon(&joint_shape(0, x1 + fr, row_c, 0.0))]);
        out.push(extrude(&n("Tabs X"), tab_h, Op::Join(b), lean, ""));
    }
    // every row; then the first (front) and last (back) rows get their own things
    let last = if ny > 1 {
        out.push(cmd("solid.pattern.rectangular", json!({"bodies": [b], "dir1": [0, 1, 0], "count1": ny, "spacing1": r4(py)})));
        "@last"
    } else {
        b
    };
    let (left, right, front, back) = (x0 - fl, x1 + fr, y0, y0 + py * ny as f64);
    let col_c = x0 + px / 2.0;
    // the half cells along the front and back are as wide as the cells, and square in the
    // corners under the side ones
    let along = |y: f64, rows: u32| [
        Block { corner: [x0 - hp * kl as f64, y], nx: kl, ny: rows, pitch: [hp; 2] },
        Block { corner: [x0, y], nx, ny: rows, pitch: [px, hp] },
        Block { corner: [x1, y], nx: kr, ny: rows, pitch: [hp; 2] },
    ];
    // Front and back filler with half cells are bodies of their own, joined with the rows at the
    // end: each change to a row costs SolidCraft a check of it, and those add up.
    let mut late = Vec::new();
    let mut front_body = b.to_string();
    if kf > 0 {
        front_body = half_strip(out, p, seeds, [left, front - ff, right - left, ff], &along(front - hp * kf as f64, kf), &n("Half cells front"));
        late.push(json!(front_body));
    } else if ff > 1e-6 {
        out.push(cmd("solid.box", json!({"corner": [r4(left), r4(front - ff), 0.0], "length": r4(right - left), "width": r4(ff),
            "height": r4(h), "operation": "join", "targets": [b]})));
    }
    let front = front - ff;
    let back = back + fb;
    corners(out, &n("Corners front"), &front_body, h, &[(p.round[0], [left, front], [1.0, 1.0]), (p.round[1], [right, front], [-1.0, 1.0])]);
    if p.sockets[1] {
        let mut v = vec![polygon(&joint_shape(1, front, col_c, gap))];
        v.extend(pattern(nx, px, 1, 0.0));
        sketch(out, 0.0, &n("Sockets Y"), v);
        out.push(extrude(&n("Sockets Y"), tab_h + CLEARANCE_TOP, Op::Cut(b), lean, ""));
    }
    // back row (the same body when there is one row)
    let mut back_body = last.to_string();
    if kb > 0 {
        back_body = half_strip(out, p, seeds, [left, back - fb, right - left, fb], &along(back - fb, kb), &n("Half cells back"));
        late.push(json!(back_body));
    } else if fb > 1e-6 {
        out.push(cmd("solid.box", json!({"corner": [r4(left), r4(back - fb), 0.0], "length": r4(right - left), "width": r4(fb),
            "height": r4(h), "operation": "join", "targets": [last]})));
    }
    corners(out, &n("Corners back"), &back_body, h, &[(p.round[2], [right, back], [-1.0, -1.0]), (p.round[3], [left, back], [1.0, -1.0])]);
    if p.tabs[1] {
        let mut v = vec![polygon(&joint_shape(1, back, col_c, 0.0))];
        v.extend(pattern(nx, px, 1, 0.0));
        sketch(out, 0.0, &n("Tabs Y"), v);
        out.push(extrude(&n("Tabs Y"), tab_h, Op::Join(last), lean, ""));
    }
    // half-grid holes differ from row to row, so they go into each row now
    let rows: Vec<&str> = if ny > 1 { vec![b, "@created"] } else { vec![b] };
    let floor = h - (PLATE_PROFILE.0 + PLATE_PROFILE.1 + PLATE_PROFILE.2 - PLATE_RIM);
    if p.magnets && half {
        sketch(out, floor, &n("Magnets"), block_holes(p.cells, p.grid_origin, p.magnet[0]));
        let mut e = extrude(&n("Magnets"), p.magnet[1], Op::Cut(b), None, "negative");
        e["params"]["targets"] = json!(rows);
        out.push(e);
    }
    if p.screws && half {
        // `@created` still names the copied rows: a cut makes no bodies
        screw_holes(out, b, p.cells, p.grid_origin, floor, json!(rows));
    }
    // and only now one plate
    if ny > 1 {
        late.insert(0, json!("@created"));
    }
    if !late.is_empty() {
        out.push(cmd("solid.combine", json!({"target": b, "tools": late, "operation": "join"})));
    }
    // Cells left out are cut away last. A cell's edge is the same as the plate's outer edge, so
    // what stays looks as if it were made that shape.
    // On a base plate the corners this leaves are rounded like the plate's own: the outer ones
    // first, while the plate is still one body (cells that only meet at a corner come apart in
    // the cut), and the inner ones by leaving them out of the cut.
    if !p.cuts.is_empty() {
        let (outer, inner) = if p.round_cuts { cut_corners(p) } else { (Vec::new(), Vec::new()) };
        let list: Vec<_> = outer.iter().map(|&(c, s)| (true, c, s)).collect();
        corners(out, &n("Left out corners"), b, h, &list);
        let shapes = p.cuts.iter().map(|&rect| cut_shape(rect, &inner)).collect();
        sketch(out, -0.5, &n("Left out"), shapes);
        out.push(extrude(&n("Left out"), h + 1.0, Op::Cut(b), None, ""));
    }
}

/// The corners the cuts leave in a piece: outer ones, to round off as the plate's own corners
/// are, and inner ones, to fill in with the same radius. Each is a point and the direction (±1,
/// ±1) into the material (outer) or into the space cut away (inner). Found by looking at the four
/// quarters around each point where cut edges and the piece's edges cross.
pub(crate) fn cut_corners(p: &Piece) -> (Vec<([f64; 2], [f64; 2])>, Vec<([f64; 2], [f64; 2])>) {
    let [px, py] = p.cells.pitch;
    let [fl, fr, ff, fb] = p.filler;
    let (x0, y0) = (p.cells.corner[0] - fl, p.cells.corner[1] - ff);
    let (x1, y1) = (p.cells.corner[0] + px * p.cells.nx as f64 + fr, p.cells.corner[1] + py * p.cells.ny as f64 + fb);
    let solid = |x: f64, y: f64| x > x0 && x < x1 && y > y0 && y < y1
        && !p.cuts.iter().any(|&[xa, ya, xb, yb]| x > xa && x < xb && y > ya && y < yb);
    let near = |v: &mut Vec<f64>, a: f64| if !v.iter().any(|&b| (a - b).abs() < 1e-6) { v.push(a) };
    let (mut xs, mut ys) = (vec![x0, x1], vec![y0, y1]);
    for &[xa, ya, xb, yb] in &p.cuts {
        for x in [xa, xb].into_iter().filter(|&x| x > x0 && x < x1) {
            near(&mut xs, x);
        }
        for y in [ya, yb].into_iter().filter(|&y| y > y0 && y < y1) {
            near(&mut ys, y);
        }
    }
    let d = 0.3;
    let (mut outer, mut inner) = (Vec::new(), Vec::new());
    for &x in &xs {
        for &y in &ys {
            // the piece's own corners are rounded already
            if (x == x0 || x == x1) && (y == y0 || y == y1) {
                continue;
            }
            let quarters = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
            let full: Vec<[f64; 2]> = quarters.iter().copied().filter(|&[sx, sy]| solid(x + sx * d, y + sy * d)).collect();
            match full.len() {
                // one quarter, or two across from each other (cells meeting at a corner)
                1 => outer.push(([x, y], full[0])),
                2 if full[0][0] != full[1][0] && full[0][1] != full[1][1] => outer.extend(full.iter().map(|&s| ([x, y], s))),
                3 => {
                    let empty = quarters.iter().copied().find(|q| !full.contains(q)).unwrap();
                    inner.push(([x, y], empty));
                }
                _ => {}
            }
        }
    }
    (outer, inner)
}

/// A cut's rectangle, with the inner corners (from `cut_corners`) at its own corners rounded
/// off with the plate's corner radius: the plate keeps that much there.
fn cut_shape([xa, ya, xb, yb]: [f64; 4], inner: &[([f64; 2], [f64; 2])]) -> Value {
    let corners = [([xa, ya], [1.0, 1.0]), ([xb, ya], [-1.0, 1.0]), ([xb, yb], [-1.0, -1.0]), ([xa, yb], [1.0, -1.0])];
    if !corners.iter().any(|c| inner.contains(c)) {
        return cmd("sketch.rectangle.two_point", json!({"p0": [r4(xa), r4(ya)], "p1": [r4(xb), r4(yb)]}));
    }
    let r = PLATE_R;
    let mut pts = Vec::new();
    for (i, &([x, y], [sx, sy])) in corners.iter().enumerate() {
        if !inner.contains(&([x, y], [sx, sy])) {
            pts.push([r4(x), r4(y)]);
            continue;
        }
        // a quarter circle round (x + sx r, y + sy r), from the side the outline comes along
        // (up or down the left and right sides before the 1st and 3rd corners) to the next
        let (cx, cy) = (x + sx * r, y + sy * r);
        for k in 0..=CORNER_STEPS {
            let t = k as f64 / CORNER_STEPS as f64;
            let a = std::f64::consts::FRAC_PI_2 * if i % 2 == 0 { t } else { 1.0 - t };
            pts.push([r4(cx - sx * r * a.cos()), r4(cy - sy * r * a.sin())]);
        }
    }
    cmd("sketch.line", json!({"points": pts, "closed": true}))
}

/// Straight steps in the quarter circle of a rounded inner corner.
const CORNER_STEPS: u32 = 8;

/// The first cell of `p`, as body `p.name`: a square block with its pocket and, when they are
/// the same in every cell, its magnet and screw holes.
pub fn first_cell(out: &mut Vec<Value>, p: &Piece) {
    let b = p.name.as_str();
    let n = |s: &str| format!("{b} {s}");
    let corner = p.cells.corner;
    let [px, py] = p.cells.pitch;
    let (a, m, c) = PLATE_PROFILE;
    let rim = PLATE_RIM;
    let h = p.h;
    let one = Block { corner, nx: 1, ny: 1, pitch: p.cells.pitch };
    sketch(out, 0.0, &n("Cell"), vec![cmd("sketch.rectangle.two_point",
        json!({"p0": [r4(corner[0]), r4(corner[1])], "p1": [r4(corner[0] + px), r4(corner[1] + py)]}))]);
    out.push(extrude(&n("Cell"), h, Op::New(b), None, ""));
    // The spec's pockets meet at knife edges; the kernel can't taper profiles that
    // touch, so each pocket keeps a 0.05 mm rim and its 45° starts 0.05 lower.
    let (r_top, r_mid) = (PLATE_R - rim, PLATE_R - c);
    sketch(out, h, &n("Pocket1"), block_rrects(one, px - 2.0 * rim, py - 2.0 * rim, r_top));
    out.push(extrude(&n("Pocket1"), c - rim, Op::Cut(b), Some(-45.0), "negative"));
    sketch(out, h - c + rim, &n("Pocket2"), block_rrects(one, px - 2.0 * c, py - 2.0 * c, r_mid));
    out.push(extrude(&n("Pocket2"), m, Op::Cut(b), None, "negative"));
    sketch(out, h - c + rim - m, &n("Pocket3"), block_rrects(one, px - 2.0 * c, py - 2.0 * c, r_mid));
    // An open frame's last cut runs a little past the underside so it goes right through.
    let last = if p.open { a + 0.2 } else { a };
    out.push(extrude(&n("Pocket3"), last, Op::Cut(b), Some(-45.0), "negative"));
    let half = px == crate::geometry::HALF_PITCH || py == crate::geometry::HALF_PITCH;
    let floor = h - (a + m + c - rim);
    if p.magnets && !half {
        sketch(out, floor, &n("Magnets"), block_holes(one, p.grid_origin, p.magnet[0]));
        out.push(extrude(&n("Magnets"), p.magnet[1], Op::Cut(b), None, "negative"));
    }
    if p.screws && !half {
        screw_holes(out, b, one, p.grid_origin, floor, json!([b]));
    }
    // Skeletonized: the floor under the pocket cut away from below, up into the pocket, but for
    // a pad round each hole (checked when parsed: four holes per pocket)
    if p.skeleton {
        let pad = crate::geometry::skeleton_pad(p.magnets, p.magnet[0], p.screws);
        if let Ok(arm) = crate::geometry::skeleton_arms(p.cells.pitch, pad) {
            let inset = a + c + SKELETON_INSET;
            let centre = [corner[0] + px / 2.0, corner[1] + py / 2.0];
            sketch(out, -0.5, &n("Skeleton"), crate::geometry::skeleton_items(centre, [px / 2.0 - inset, py / 2.0 - inset], arm));
            out.push(extrude(&n("Skeleton"), floor + 0.6, Op::Cut(b), None, "positive"));
        }
    }
}

/// How far a skeletonized plate's cut stays inside the bottom of its pocket (mm), so the two
/// don't share an edge.
const SKELETON_INSET: f64 = 0.4;

/// How many half cells `p` gets in its filler.
pub fn half_cell_count(p: &Piece) -> u32 {
    let [fl, fr, ff, fb] = p.filler.map(|f| half_columns(p, f));
    (fl + fr) * p.cells.ny + (ff + fb) * (p.cells.nx + fl + fr)
}

/// How many rows of half cells (21 mm) fit in filler `f` beside `p`'s cells: none unless the
/// piece asks for them and its grid is Gridfinity's (a half cell must line up with half bins).
pub fn half_columns(p: &Piece, f: f64) -> u32 {
    let gridfinity = p.cells.pitch.iter().all(|&s| s == PITCH || s == HALF_PITCH);
    if !p.half_cells || !gridfinity {
        return 0;
    }
    ((f + 1e-6) / HALF_PITCH).floor() as u32
}

/// Filler `[x, y, w, d]` with half cells in `blocks` (which together make a rectangle), as a
/// body of its own: half cells copied from `seeds`, and solid boxes for the rest, joined (each
/// pocket's cuts cost more than copies, and cuts into a bigger body more again). Returns the
/// body's name.
fn half_strip(out: &mut Vec<Value>, p: &Piece, seeds: &mut Seeds, rect: [f64; 4], blocks: &[Block], name: &str) -> String {
    let h = r4(p.h);
    let boxed = |[x, y, w, d]: [f64; 4]| json!({"corner": [r4(x), r4(y), 0.0], "length": r4(w), "width": r4(d), "height": h});
    let blocks: Vec<&Block> = blocks.iter().filter(|b| b.nx * b.ny > 0).collect();
    let mut bodies = Vec::new();
    for (i, b) in blocks.iter().enumerate() {
        let body = seeds.place(out, p, b.corner, b.pitch, &format!("{name} {}", i + 1));
        if b.nx * b.ny > 1 {
            out.push(cmd("solid.pattern.rectangular", json!({"bodies": [body], "dir1": [1, 0, 0], "count1": b.nx,
                "spacing1": r4(b.pitch[0]), "dir2": [0, 1, 0], "count2": b.ny, "spacing2": r4(b.pitch[1]), "@aside": true})));
            out.push(cmd("solid.combine", json!({"target": body, "tools": ["@aside"], "operation": "join"})));
        }
        bodies.push(json!(body));
    }
    let x0 = blocks.iter().map(|b| b.corner[0]).fold(f64::INFINITY, f64::min);
    let y0 = blocks.iter().map(|b| b.corner[1]).fold(f64::INFINITY, f64::min);
    let x1 = blocks.iter().map(|b| b.corner[0] + b.pitch[0] * b.nx as f64).fold(f64::NEG_INFINITY, f64::max);
    let y1 = blocks.iter().map(|b| b.corner[1] + b.pitch[1] * b.ny as f64).fold(f64::NEG_INFINITY, f64::max);
    let first = bodies[0].as_str().unwrap_or_default().to_string();
    let mut tools: Vec<Value> = bodies[1..].to_vec();
    for (i, r) in rest(rect, [x0, y0, x1 - x0, y1 - y0]).into_iter().enumerate() {
        let rest_name = format!("{name} rest{}", i + 1);
        let mut b = boxed(r);
        b["operation"] = json!("new");
        b["body_name"] = json!(rest_name);
        out.push(cmd("solid.box", b));
        tools.push(json!(rest_name));
    }
    if !tools.is_empty() {
        out.push(cmd("solid.combine", json!({"target": first, "tools": tools, "operation": "join"})));
    }
    first
}

/// What is left of rectangle `outer` (`[x, y, w, d]`) around `inner`, as up to four rectangles:
/// the bands in front of and behind it, full width, then the pieces left and right of it.
pub fn rest(outer: [f64; 4], inner: [f64; 4]) -> Vec<[f64; 4]> {
    let [ox, oy, ow, od] = outer;
    let [ix, iy, iw, id] = inner;
    let (ox1, oy1, ix1, iy1) = (ox + ow, oy + od, ix + iw, iy + id);
    let mut v = Vec::new();
    let mut push = |r: [f64; 4]| if r[2] > 1e-6 && r[3] > 1e-6 { v.push(r) };
    push([ox, oy, ow, iy - oy]);
    push([ox, iy1, ow, oy1 - iy1]);
    push([ox, iy, ix - ox, id]);
    push([ix1, iy, ox1 - ix1, id]);
    v
}

/// Cut half-cell pockets, the same profile as a cell's, into `body` at `cells`. No magnet or
/// screw holes: they sit on the 42 mm grid, outside these cells.
pub(crate) fn half_pockets(out: &mut Vec<Value>, name: &str, body: &str, p: &Piece, cells: Block) {
    let (a, m, c) = PLATE_PROFILE;
    let rim = PLATE_RIM;
    let (h, [sx, sy]) = (p.h, cells.pitch);
    let shapes = |inset: f64, r: f64| block_rrects(cells, sx - 2.0 * inset, sy - 2.0 * inset, r);
    let (r_top, r_mid) = (PLATE_R - rim, PLATE_R - c);
    sketch(out, h, &format!("{name} 1"), shapes(rim, r_top));
    out.push(extrude(&format!("{name} 1"), c - rim, Op::Cut(body), Some(-45.0), "negative"));
    sketch(out, h - c + rim, &format!("{name} 2"), shapes(c, r_mid));
    out.push(extrude(&format!("{name} 2"), m, Op::Cut(body), None, "negative"));
    sketch(out, h - c + rim - m, &format!("{name} 3"), shapes(c, r_mid));
    let last = if p.open { a + 0.2 } else { a };
    out.push(extrude(&format!("{name} 3"), last, Op::Cut(body), Some(-45.0), "negative"));
}

/// Round corners of `body`: cut away what lies outside a `PLATE_R` arc at each corner given
/// (whether to, its point, and which way is inside along X and Y).
fn corners(out: &mut Vec<Value>, name: &str, body: &str, h: f64, list: &[(bool, [f64; 2], [f64; 2])]) {
    let r = PLATE_R;
    let mut items = Vec::new();
    let mut picks = Vec::new();
    for &(on, [x, y], [sx, sy]) in list {
        if !on {
            continue;
        }
        items.push(cmd("sketch.rectangle.two_point", json!({"p0": [r4(x), r4(y)], "p1": [r4(x + sx * r), r4(y + sy * r)]})));
        items.push(circle(x + sx * r, y + sy * r, 2.0 * r));
        // a point in the corner, outside the arc
        picks.push(json!({"point": [r4(x + sx * 0.3), r4(y + sy * 0.3)]}));
    }
    if items.is_empty() {
        return;
    }
    sketch(out, 0.0, name, items);
    let mut e = extrude(name, h, Op::Cut(body), None, "");
    e["params"]["profiles"] = json!(picks);
    out.push(e);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{baseplate_piece, BaseplateOptions};
    use crate::geometry::{MAGNET, MAGNET_DEPTH};

    #[test]
    fn corners_left_by_cells_left_out_are_rounded() {
        // kinghat's plate (#2): 3 x 3 without the back left, the middle and the front right cell
        let o = BaseplateOptions { nx: 3, ny: 3, pitch: [PITCH; 2], open: false, skeleton: false, magnets: false, magnet: MAGNET, screws: false,
            filler: [0.0; 4], half_cells: false, origin: [0.0, 0.0], name: "P".into(), leave_out: vec![[1, 3], [2, 2], [3, 1]] };
        let (mut outer, mut inner) = cut_corners(&baseplate_piece(&o));
        let key = |v: &([f64; 2], [f64; 2])| format!("{:?}", v);
        outer.sort_by_key(key);
        inner.sort_by_key(key);
        let p = PITCH;
        let mut want_outer = vec![
            ([0.0, 2.0 * p], [1.0, -1.0]), ([p, 3.0 * p], [1.0, -1.0]),
            ([p, 2.0 * p], [-1.0, -1.0]), ([p, 2.0 * p], [1.0, 1.0]),
            ([2.0 * p, p], [-1.0, -1.0]), ([2.0 * p, p], [1.0, 1.0]),
            ([2.0 * p, 0.0], [-1.0, 1.0]), ([3.0 * p, p], [-1.0, 1.0]),
        ];
        want_outer.sort_by_key(key);
        assert_eq!(outer, want_outer);
        let mut want_inner = vec![([p, p], [1.0, 1.0]), ([2.0 * p, 2.0 * p], [-1.0, -1.0])];
        want_inner.sort_by_key(key);
        assert_eq!(inner, want_inner);
    }

    fn plate(magnets: bool, screws: bool, pitch: f64) -> Vec<Value> {
        let o = BaseplateOptions { nx: 2, ny: 3, pitch: [pitch; 2], open: false, skeleton: false, magnets, magnet: MAGNET, screws, filler: [0.0; 4],
            half_cells: false, origin: [0.0, 0.0], name: "P".into(), leave_out: vec![] };
        let mut out = Vec::new();
        piece_commands(&mut out, &baseplate_piece(&o));
        out
    }

    /// The circles drawn in sketch `name`, as (x, y, diameter), and the extrude that uses it.
    fn holes(c: &[Value], name: &str) -> (Vec<(f64, f64, f64)>, Option<Value>) {
        let start = c.iter().position(|v| v["command"] == "sketch.create" && v["params"]["name"] == name);
        let Some(start) = start else { return (Vec::new(), None) };
        let circles = c[start..].iter().take_while(|v| v["command"] != "sketch.finish")
            .filter(|v| v["command"] == "sketch.circle.center")
            .map(|v| (v["params"]["center"][0].as_f64().unwrap(), v["params"]["center"][1].as_f64().unwrap(),
                v["params"]["diameter"].as_f64().unwrap()))
            .collect();
        let e = c.iter().find(|v| v["command"] == "solid.extrude" && v["params"]["sketch"] == name).cloned();
        (circles, e)
    }

    #[test]
    fn a_floor_holds_the_countersink_and_the_magnet_above_it() {
        let depth = PLATE_PROFILE.0 + PLATE_PROFILE.1 + PLATE_PROFILE.2;
        assert!((plate_height(false, false, true, MAGNET_DEPTH) - plate_height(false, true, false, MAGNET_DEPTH)).abs() < 1e-9);
        let floor = plate_height(false, true, true, MAGNET_DEPTH) - depth + PLATE_RIM;
        // under the magnet hole: the countersink, then 0.6 mm for the magnet to rest on
        assert!((floor - MAGNET_DEPTH - SCREW_SINK - 0.65).abs() < 1e-9);
        assert!((plate_height(true, false, true, MAGNET_DEPTH) - plate_height(true, false, false, MAGNET_DEPTH)).abs() < 1e-9);
        assert!((SCREW_SINK - 1.7).abs() < 1e-9);
    }

    #[test]
    fn screw_holes_go_where_the_magnets_do() {
        for pitch in [PITCH, HALF_PITCH] {
            let c = plate(true, true, pitch);
            let (mags, _) = holes(&c, "P Magnets");
            let (screws, hole) = holes(&c, "P Screws");
            let (sinks, sink) = holes(&c, "P Screw countersinks");
            let at = |v: &[(f64, f64, f64)]| v.iter().map(|&(x, y, _)| (x, y)).collect::<Vec<_>>();
            assert!(!mags.is_empty());
            assert_eq!(at(&mags), at(&screws));
            assert_eq!(at(&mags), at(&sinks));
            assert!(screws.iter().all(|h| h.2 == PLATE_SCREW_D) && sinks.iter().all(|h| h.2 == PLATE_SCREW_HEAD_D));
            let (hole, sink) = (hole.unwrap(), sink.unwrap());
            // both cut up from the underside, the countersink narrowing as it goes
            assert_eq!((hole["params"]["direction"].clone(), sink["params"]["direction"].clone()), (json!("positive"), json!("positive")));
            assert_eq!(sink["params"]["taper"], json!(-45.0));
            assert_eq!(hole["params"]["operation"], json!("cut"));
        }
        // and without magnets in the same spots
        let (with, _) = holes(&plate(true, true, PITCH), "P Screws");
        let (without, _) = holes(&plate(false, true, PITCH), "P Screws");
        assert_eq!(with, without);
        assert!(holes(&plate(false, true, PITCH), "P Magnets").0.is_empty());
        assert!(holes(&plate(true, false, PITCH), "P Screws").0.is_empty());
    }
}
