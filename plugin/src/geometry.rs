//! Gridfinity bins and baseplates as a list of SolidCraft commands.
//!
//! The shapes are those of `gen/gridfinity.py`, whose output was checked against the spec in
//! research/SPEC.md by measuring the exported STL. The plugin builds them differently (one
//! cell made and repeated, so big grids stay within SolidCraft's 256 calls and 30 s a run);
//! `gen/volumes.json` holds the volumes SolidCraft measured for both, which must match.

use serde_json::{json, Value};

pub const PITCH: f64 = 42.0;
/// Half-grid bins: four feet of 21 mm in one 42 mm baseplate pocket.
pub const HALF_PITCH: f64 = 21.0;
pub const UNIT_H: f64 = 7.0;
const GAP: f64 = 0.5;
/// The room a bin leaves on each side, to its neighbours and the baseplate's pockets: half the
/// spec's gap, unless the bin asks for another (`BinOptions::clearance`).
pub const CLEARANCE: f64 = GAP / 2.0;
const FOOT: (f64, f64, f64) = (0.8, 1.8, 2.15);
const FOOT_TOP_R: f64 = 3.75;
pub(crate) const FLOOR_Z: f64 = 6.0;
const WALL: f64 = 0.95;
/// Eco bins: walls, and the shell of the hollow feet and the floor (two lines of a 0.4 mm nozzle).
const ECO_WALL: f64 = 0.8;
const LIP: (f64, f64, f64) = (0.7, 1.8, 1.9);
const LIP_FLAT: f64 = 0.3;
const LIP_SUPPORT: f64 = 1.2;
const DIVIDER: f64 = 1.2;
/// How far a label tab reaches out from the back wall (mm); its underside slopes at 45°.
/// Label tab width (front to back) by default, and the room it may take at most.
pub(crate) const LABEL_W: f64 = 12.0;
pub(crate) const LABEL_W_MAX: f64 = 30.0;
/// The largest radius an Auto scoop gets: a fingertip's curve, more only wastes room.
pub(crate) const SCOOP_AUTO_MAX: f64 = 18.0;
/// Largest automatic label text (capital height, mm).
pub(crate) const LABEL_TEXT_MAX: f64 = 6.0;
/// Room kept clear beside and in front of/behind label text (mm).
const LABEL_MARGIN: f64 = 1.0;
const LABEL_MARGIN_Y: f64 = 0.5;
/// Straight steps in a scoop's quarter circle.
const SCOOP_STEPS: u32 = 8;
const HOLE_OFFSET: f64 = 13.0;
pub(crate) const MAGNET_D: f64 = 6.5;
pub(crate) const MAGNET_DEPTH: f64 = 2.4;
/// The standard magnet hole: diameter and depth (mm), for 6 x 2 mm magnets.
pub(crate) const MAGNET: [f64; 2] = [MAGNET_D, MAGNET_DEPTH];
const SCREW_D: f64 = 3.0;
const SCREW_DEPTH: f64 = 6.0;
/// Baseplate screw holes, at the magnet spots: M3 clearance through the floor, countersunk 90°
/// from the underside so a flat-head screw (ISO 10642, head up to 6.72 mm) sits flush and goes
/// up into a bin's screw hole.
pub(crate) const PLATE_SCREW_D: f64 = 3.4;
pub(crate) const PLATE_SCREW_HEAD_D: f64 = 6.8;
pub(crate) const PLATE_PROFILE: (f64, f64, f64) = (0.7, 1.8, 2.15);
pub(crate) const PLATE_R: f64 = 4.0;
pub(crate) const PLATE_RIM: f64 = 0.05;

#[derive(Debug, Clone, PartialEq)]
pub struct BinOptions {
    pub nx: u32,
    pub ny: u32,
    /// Cell size in mm along X and Y: PITCH (full grid), HALF_PITCH, or a custom size.
    pub pitch: [f64; 2],
    pub units: f64,
    /// The height (units) that scoop and label tab sizes are worked out for: the bin's own. A
    /// bin whose height then changes in Parameters keeps them as they were.
    pub sized_units: f64,
    pub magnets: bool,
    /// Magnet hole diameter and depth (mm).
    pub magnet: [f64; 2],
    pub screws: bool,
    pub div_x: u32,
    pub div_y: u32,
    pub lip: bool,
    /// Ridges on the stacking lip at the lines between cells, so smaller bins stacked on this one
    /// don't slide along it (Gridfinity Extended's lip notches).
    pub lip_notches: bool,
    /// Filled up to the top of the walls (no cavity, no dividers), for cutting custom holders.
    pub solid: bool,
    /// Thin walls, a thin floor and hollow feet, to save filament and print time.
    pub eco: bool,
    /// Solid bins: top of the fill, mm from the bottom of the bin (0: up to the top of the walls).
    /// Above it the bin is hollow, so another bin stacks on top clear of what sits in the cutout.
    pub fill: f64,
    /// Rounded floor along the front wall of each compartment, to scoop items out (mm, 0: none).
    pub scoop: f64,
    /// The scoop's radius worked out from the compartment instead (`scoop` is then unused).
    pub scoop_auto: bool,
    /// A shelf along the back wall of each compartment, at the top, to put a label on.
    pub label: bool,
    /// The shelf's width, front to back (mm).
    pub label_w: f64,
    /// The tab is for a sticker, not printed text: the back wall is made flush with the stacking
    /// lip, so the lip doesn't hang over the back of the sticker.
    pub sticker: bool,
    /// Text on the label tabs, one per compartment: back row first, left to right ("" for none).
    pub label_text: Vec<String>,
    /// Capital height of the label text (mm, 0: as big as fits).
    pub text_size: f64,
    /// How far the label text stands up from the tab (mm). It is a body of its own, so it can
    /// be printed in another filament.
    pub text_height: f64,
    /// Label text sunk into the tab, its top flush with the tab, instead of standing up from it.
    pub flush: bool,
    /// Engraved: cut into the tab, with no text body (flush is set too, for where it sits).
    pub engraved: bool,
    /// Flush and one layer deep (OUTLINE_DEPTH), so a slicer prints it as the tab's top layer in
    /// another colour.
    pub outline: bool,
    /// The icon before every label's text, unless the label names its own ("[nut] M3").
    pub icon: Option<crate::icons::Icon>,
    /// Font of the label text: an installed family or a font file ("": the built-in font).
    pub font: String,
    /// Wall moved out past the grid on the left, right, front and back (mm), so the bin reaches
    /// over a baseplate's filler. The part outside the grid has a flat bottom instead of feet.
    pub filler: [f64; 4],
    /// Wall thickness (mm), inward from the outside (0: WALL, or ECO_WALL for eco bins).
    pub wall: f64,
    /// The bin's corner, filler included.
    pub origin: [f64; 2],
    pub name: String,
    /// A lid made beside the bin, to sit in its stacking lip.
    pub lid: Lid,
    /// The room between the lid's plug and the stacking lip, on each side (mm): less holds tighter.
    pub lid_fit: f64,
    /// Cells left out, column-row from 1 at the front left, for an L, T or other shape: the walls,
    /// lip, inside and lid follow the cells that are left (no filler with these).
    pub leave_out: Vec<[u32; 2]>,
    /// Compartments of their own sizes on the grid the dividers make (div_x + 1 by div_y + 1),
    /// in reading order; empty: every grid cell is a compartment.
    pub comps: Vec<Comp>,
    /// The room the bin leaves on each side, to its neighbours and the pockets it stands in (mm,
    /// CLEARANCE by default): the walls, the feet and a lid follow it.
    pub clearance: f64,
    /// Half a cell more along X and Y (a 1.5 or 2.5 wide bin on the 42 mm grid): a row of half
    /// feet (21 mm) at the right or the back, beside the full ones, for a base plate's half cells.
    pub half: [bool; 2],
}

/// A compartment: grid columns `c0..c1` and rows `r0..r1` (from the front), and how deep it is
/// below the top of the inside (mm, 0: down to the floor).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comp {
    pub c0: u32,
    pub c1: u32,
    pub r0: u32,
    pub r1: u32,
    pub depth: f64,
}

/// A bin's lid: none, flat on top, or with a stacking lip on top, so another bin stands on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lid {
    None,
    Flat,
    Stackable,
}

/// The lid's plate above its plug (mm), and the gap between the bin and the lid made beside it.
const LID_PLATE: f64 = 2.0;
pub(crate) const LID_GAP: f64 = 10.0;
/// A flat lid's hollow plug: the ring's thickness at its tip.
const LID_RING: f64 = 1.6;
/// A stackable lid's grid: the wall left at the edge where its pockets' tops stop (mm).
const LID_GRID_WALL: f64 = 0.4;
/// The lid's fit by default: tighter than a bin stacked in the lip (GAP / 2), so it stays on.
pub(crate) const LID_FIT: f64 = 0.15;

/// Height of the inside of a bin above its floor: the highest a solid bin's fill can stop below
/// the walls (mm from the bottom of the bin).
pub fn bin_inside_top(units: f64, lip: bool, wall: f64) -> f64 {
    inside_top(units, lip, bin_wall(false, wall))
}

/// A bin's outside size (mm): width and depth less the gap, height with the stacking lip.
pub fn bin_size(o: &BinOptions) -> [f64; 3] {
    let (_, _, w, d) = o.outline();
    [w, d, UNIT_H * o.units + if o.lip { LIP.0 + LIP.1 + LIP.2 - LIP_FLAT } else { 0.0 }]
}

/// The wall a bin gets: the one asked for, or the standard one (0).
pub fn bin_wall(eco: bool, wall: f64) -> f64 {
    if wall > 0.0 { wall } else if eco { ECO_WALL } else { WALL }
}

fn inside_top(units: f64, lip: bool, wall: f64) -> f64 {
    let height = UNIT_H * units;
    // a wall thicker than the lip has no slope under the lip support, just a ledge
    if lip { height - LIP_SUPPORT - (LIP.0 + LIP.2 - wall).max(0.0) } else { height }
}

/// The outline of a shape made of grid cells (`nx` x `ny`, without `leave_out`), in cell units:
/// its corners in order, anticlockwise seen from above, each with whether it is convex. Refuses
/// cells that hang together only at a corner, cells cut off from the others and a shape with a
/// hole in it: none of those has one outline to follow.
pub fn cell_outline(nx: u32, ny: u32, leave_out: &[[u32; 2]]) -> Result<Vec<([i64; 2], bool)>, String> {
    let on = |c: i64, r: i64| c >= 0 && r >= 0 && c < nx as i64 && r < ny as i64 && !leave_out.contains(&[c as u32 + 1, r as u32 + 1]);
    // every cell's edges, anticlockwise; an edge two cells share runs both ways and drops out
    let mut next: std::collections::BTreeMap<[i64; 2], Vec<[i64; 2]>> = Default::default();
    let mut count = 0;
    for c in 0..nx as i64 {
        for r in 0..ny as i64 {
            if !on(c, r) {
                continue;
            }
            for (side, a, b) in [((0, -1), [c, r], [c + 1, r]), ((1, 0), [c + 1, r], [c + 1, r + 1]),
                                 ((0, 1), [c + 1, r + 1], [c, r + 1]), ((-1, 0), [c, r + 1], [c, r])] {
                if !on(c + side.0, r + side.1) {
                    next.entry(a).or_default().push(b);
                    count += 1;
                }
            }
        }
    }
    if next.values().any(|v| v.len() > 1) {
        return Err("Leave out cells: two cells of the bin would touch only at a corner; leave out one more, or one fewer".into());
    }
    let start = *next.keys().next().ok_or("Leave out cells: that leaves no cells")?;
    let mut loop_pts = vec![start];
    let mut at = next[&start][0];
    while at != start {
        loop_pts.push(at);
        at = next[&at][0];
    }
    if loop_pts.len() != count {
        return Err("Leave out cells: the cells left must hang together, with no hole in the middle; \
            leave out cells along the edge".into());
    }
    // keep the corners only, with which way each turns
    let n = loop_pts.len();
    let mut corners = Vec::new();
    for i in 0..n {
        let (p, q, r) = (loop_pts[(i + n - 1) % n], loop_pts[i], loop_pts[(i + 1) % n]);
        let (din, dout) = ([q[0] - p[0], q[1] - p[1]], [r[0] - q[0], r[1] - q[1]]);
        let cross = din[0] * dout[1] - din[1] * dout[0];
        if cross != 0 {
            corners.push((q, cross > 0));
        }
    }
    Ok(corners)
}

/// The sketch items for a shape's outline (see `cell_outline`), the cells' edges moved in by
/// `inset`: a closed line, its convex corners rounded to `r_out` and its inner ones to `r_in`. It
/// must come first in its sketch: the corners are named by the line's points (`l1.start`, ...).
pub(crate) fn shape_items(corners: &[([i64; 2], bool)], corner: [f64; 2], pitch: [f64; 2], inset: f64, r_out: f64, r_in: f64) -> Vec<Value> {
    let n = corners.len();
    let pt = |i: usize| {
        let ([c, r], _) = corners[i % n];
        [corner[0] + pitch[0] * c as f64, corner[1] + pitch[1] * r as f64]
    };
    let mut pts = Vec::new();
    for i in 0..n {
        let (p, q, r) = (pt(i + n - 1), pt(i), pt(i + 1));
        let unit = |a: [f64; 2], b: [f64; 2]| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy);
            [dx / l, dy / l]
        };
        let (din, dout) = (unit(p, q), unit(q, r));
        // the inside is on the left of each edge: move the corner in along both edges' normals
        pts.push(json!([r4(q[0] + inset * (-din[1] - dout[1])), r4(q[1] + inset * (din[0] + dout[0]))]));
    }
    let id = |i: usize| if i == 0 { "l1.start".to_string() } else { format!("l{i}.end") };
    let (convex, inner): (Vec<usize>, Vec<usize>) = (0..n).partition(|&i| corners[i].1);
    let mut v = vec![cmd("sketch.line", json!({"points": pts, "closed": true}))];
    for (list, r) in [(convex, r_out), (inner, r_in)] {
        if !list.is_empty() && r > 0.0 {
            v.push(cmd("sketch.fillet", json!({"points": list.iter().map(|&i| id(i)).collect::<Vec<_>>(), "radius": r4(r)})));
        }
    }
    v
}

impl BinOptions {
    /// The compartments in reading order (back row first, left to right): the custom ones, or
    /// one per grid cell.
    pub fn compartments(&self) -> Vec<Comp> {
        if !self.comps.is_empty() {
            return self.comps.clone();
        }
        let (cols, rows) = (self.div_x + 1, self.div_y + 1);
        (0..rows).rev().flat_map(|r| (0..cols).map(move |c| Comp { c0: c, c1: c + 1, r0: r, r1: r + 1, depth: 0.0 })).collect()
    }

    /// The bin's outline `inset` in from its outside, as sketch items, moved `dx` along X (for
    /// the lid beside it): a rounded rectangle, or the shape the cells left make. Corners on the
    /// outside are rounded as the feet are, less the inset; inner corners by GAP / 2 + the inset,
    /// so the walls keep their thickness around them.
    pub(crate) fn shape(&self, inset: f64, dx: f64) -> Vec<Value> {
        let r_out = (FOOT_TOP_R - inset).max(0.2);
        if self.leave_out.is_empty() {
            let (cx, cy, w, d) = self.outline();
            return vec![rrect(cx + dx, cy, w - 2.0 * inset, d - 2.0 * inset, r_out)];
        }
        let corners = cell_outline(self.nx, self.ny, &self.leave_out).expect("checked when parsed");
        let g = self.grid_corner();
        shape_items(&corners, [g[0] + dx, g[1]], self.pitch, self.clearance + inset, r_out, self.clearance + inset)
    }

    /// The pockets a notched lip is cut to, one per cell (x0, y0, x1, y1, on the cells' lines):
    /// 42 mm ones on the half grid too, so a full foot still fits, with 21 mm ones where only
    /// those do. The outer ones reach over any filler.
    fn lip_pockets(&self) -> Vec<[f64; 4]> {
        let g = self.grid_corner();
        let axis = |a: usize, n: u32| {
            let (group, p) = if self.pitch == [HALF_PITCH; 2] { (2, HALF_PITCH) } else { (1, self.pitch[a]) };
            let mut v: Vec<(u32, u32, f64, f64)> = (0..n).step_by(group as usize)
                .map(|i| (i, (i + group).min(n), g[a] + p * i as f64, g[a] + p * (i + group).min(n) as f64)).collect();
            if self.half[a] {
                let end = g[a] + p * n as f64;
                v.push((n, n + 1, end, end + HALF_PITCH));
            }
            v[0].2 -= self.filler[2 * a];
            v.last_mut().expect("a bin has cells").3 += self.filler[2 * a + 1];
            v
        };
        let on = |c: u32, r: u32| !self.leave_out.contains(&[c + 1, r + 1]);
        let (xs, ys) = (axis(0, self.nx), axis(1, self.ny));
        let mut v = Vec::new();
        for &(r0, r1, y0, y1) in &ys {
            for &(c0, c1, x0, x1) in &xs {
                let cells: Vec<(u32, u32)> = (r0..r1).flat_map(|r| (c0..c1).map(move |c| (c, r))).collect();
                if cells.iter().all(|&(c, r)| on(c, r)) {
                    v.push([x0, y0, x1, y1]);
                } else {
                    // a shaped half-grid bin: the 21 mm cells that are left of a 42 mm one
                    v.extend(cells.into_iter().filter(|&(c, r)| on(c, r)).map(|(c, r)| {
                        let (x, y) = (x0 + self.pitch[0] * (c - c0) as f64, y0 + self.pitch[1] * (r - r0) as f64);
                        [x, y, x + self.pitch[0], y + self.pitch[1]]
                    }));
                }
            }
        }
        v
    }

    /// Whether the lip gets notches: a bin of one cell has no line between cells to put them on.
    fn notched(&self) -> bool {
        self.lip && self.lip_notches && self.lip_pockets().len() > 1
    }

    /// The top of the lip `inset` in from the bin's outside, moved `dx` along X, as `shape` is:
    /// with notches a rounded rectangle for each pocket instead of one shape round them all.
    /// `flipped`: mirrored front to back, for a lid that is turned over to go on.
    fn lip_top(&self, inset: f64, dx: f64, flipped: bool) -> Vec<Value> {
        if !self.notched() {
            return self.shape(inset, dx);
        }
        let i = 2.0 * (self.clearance + inset);
        let mut pockets = self.lip_pockets();
        if flipped {
            let cy = self.outline().1;
            pockets.iter_mut().for_each(|q| (q[1], q[3]) = (2.0 * cy - q[3], 2.0 * cy - q[1]));
        }
        pocket_blocks(pockets).into_iter()
            .flat_map(|mut b| {
                b.corner[0] += dx;
                block_rrects(b, b.pitch[0] - i, b.pitch[1] - i, (FOOT_TOP_R - inset).max(0.2))
            }).collect()
    }

    /// Whether the point (x, y) lies in one of the cells left out.
    pub(crate) fn left_out_at(&self, x: f64, y: f64) -> bool {
        let g = self.grid_corner();
        let (c, r) = (((x - g[0]) / self.pitch[0]).floor(), ((y - g[1]) / self.pitch[1]).floor());
        c >= 0.0 && r >= 0.0 && self.leave_out.contains(&[c as u32 + 1, r as u32 + 1])
    }

    /// Whether the compartments get a scoop.
    pub fn has_scoop(&self) -> bool {
        self.scoop_auto || self.scoop > 0.0
    }

    /// The label tab's width in a compartment `depth` deep: as asked, but at most half the
    /// compartment. A bin of any height takes it: in a low one the tab stands on the floor.
    pub fn label_width(&self, depth: f64) -> f64 {
        self.label_w.min(depth / 2.0)
    }

    /// The scoop's radius in a compartment `depth` deep with a label tab `label` wide. Auto: the
    /// smallest of the height inside, the depth / 2.5 and SCOOP_AUTO_MAX, so it never reaches
    /// over the front wall or takes much of a shallow compartment's floor. It always leaves
    /// room for the label tab.
    pub fn scoop_radius(&self, depth: f64, label: f64) -> f64 {
        let room = self.sized_top() - self.floor();
        let r = if self.scoop_auto { room.min(depth / 2.5).min(SCOOP_AUTO_MAX) } else { self.scoop };
        r.min(depth - label - 1.0).min(room)
    }

    fn wall(&self) -> f64 {
        bin_wall(self.eco, self.wall)
    }

    /// The front and back walls' thickness. Where the stacking lip's overhang is in the way, the
    /// wall is made as thick as the lip, so its inside is flush with the lip's: in front over a
    /// scoop, at the back over a tab for a sticker. The side walls stay as they are.
    pub(crate) fn front_back_walls(&self) -> (f64, f64) {
        let wall = self.wall();
        let flush = |on: bool| if on && self.lip && !self.solid { wall.max(LIP.0 + LIP.2) } else { wall };
        (flush(self.has_scoop()), flush(self.label && self.sticker))
    }

    /// The inside along X as seen from above: its left side and its width. The stacking lip
    /// reaches in over the side walls, so the compartments are spaced across what it leaves
    /// open, and their label tabs look the same width (the outer ones are wider underneath).
    pub(crate) fn opening_x(&self) -> (f64, f64) {
        let (cx, _, w, _) = self.outline();
        let side = if self.lip && !self.solid { self.wall().max(LIP.0 + LIP.2) } else { self.wall() };
        (cx - w / 2.0 + side, w - 2.0 * side)
    }

    /// The middle of divider `k` (from 1) across X: the compartments between them are all as
    /// wide, the dividers' own thickness left out.
    pub(crate) fn divider_x(&self, k: u32) -> f64 {
        let (x0, ow) = self.opening_x();
        let each = (ow - self.div_x as f64 * DIVIDER) / (self.div_x + 1) as f64;
        x0 + each * k as f64 + DIVIDER * (k as f64 - 0.5)
    }

    /// The inside along Y, past the front and back walls: its front and its depth.
    fn inside_y(&self) -> (f64, f64) {
        let (_, cy, _, d) = self.outline();
        let (front, back) = self.front_back_walls();
        (cy - d / 2.0 + front, d - front - back)
    }

    /// Top of the floor inside the bin: an eco bin's thin floor lies right on its feet.
    pub(crate) fn floor(&self) -> f64 {
        if self.eco { FOOT.0 + FOOT.1 + FOOT.2 + ECO_WALL } else { FLOOR_Z }
    }

    /// The top of the inside at the height scoops and label tabs are sized for.
    pub fn sized_top(&self) -> f64 {
        inside_top(self.sized_units, self.lip, self.wall())
    }

    /// The blocks of feet: the full cells, then with a half size the row of half feet at the
    /// right, the one at the back and the half-by-half one in their corner.
    pub(crate) fn foot_blocks(&self) -> Vec<Block> {
        let g = self.grid_corner();
        let [px, py] = self.pitch;
        let (rx, ry) = (g[0] + px * self.nx as f64, g[1] + py * self.ny as f64);
        let mut v = vec![Block { corner: g, nx: self.nx, ny: self.ny, pitch: self.pitch }];
        if self.half[0] {
            v.push(Block { corner: [rx, g[1]], nx: 1, ny: self.ny, pitch: [HALF_PITCH, py] });
        }
        if self.half[1] {
            v.push(Block { corner: [g[0], ry], nx: self.nx, ny: 1, pitch: [px, HALF_PITCH] });
        }
        if self.half[0] && self.half[1] {
            v.push(Block { corner: [rx, ry], nx: 1, ny: 1, pitch: [HALF_PITCH; 2] });
        }
        v
    }

    /// Corner of the grid the feet stand on: past the filler on the left and front.
    pub(crate) fn grid_corner(&self) -> [f64; 2] {
        [self.origin[0] + self.filler[0], self.origin[1] + self.filler[2]]
    }

    /// The bin's outline, filler included: centre x, y and size w, d.
    pub(crate) fn outline(&self) -> (f64, f64, f64, f64) {
        let [fl, fr, ff, fb] = self.filler;
        let [hx, hy] = self.half.map(|h| if h { HALF_PITCH } else { 0.0 });
        let (gw, gd) = (self.pitch[0] * self.nx as f64 + hx + fl + fr, self.pitch[1] * self.ny as f64 + hy + ff + fb);
        (self.origin[0] + gw / 2.0, self.origin[1] + gd / 2.0, gw - 2.0 * self.clearance, gd - 2.0 * self.clearance)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BaseplateOptions {
    pub nx: u32,
    pub ny: u32,
    /// Pocket size in mm along X and Y: PITCH (full grid), HALF_PITCH, or a custom size.
    pub pitch: [f64; 2],
    /// Frame only: the pockets go right through (no floor, so no magnet or screw holes).
    pub open: bool,
    /// Skeletonized: the floor under each pocket cut away but for pads round the holes.
    pub skeleton: bool,
    pub magnets: bool,
    /// Magnet hole diameter and depth (mm).
    pub magnet: [f64; 2],
    pub screws: bool,
    /// Filler beside the pockets: left, right, front, back (mm).
    pub filler: [f64; 4],
    /// Half cells (21 mm pockets) in the filler where they fit, the rest solid.
    pub half_cells: bool,
    pub origin: [f64; 2],
    pub name: String,
    /// Cells left out, so the plate fits a space that isn't a rectangle: column and row, from 1,
    /// counted from the front left.
    pub leave_out: Vec<[u32; 2]>,
}

pub(crate) fn r4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

/// About how wide a text is in the built-in font (Liberation Sans), `h` its capital height (mm).
pub(crate) fn text_width(s: &str, h: f64) -> f64 {
    s.chars().map(|c| h * if c.is_whitespace() { 0.35 } else if c.is_uppercase() || c.is_ascii_digit() { 0.85 }
        else if c.is_lowercase() { 0.68 } else { 0.55 }).sum()
}

/// The label body's colour.
const LABEL_COLOUR: &str = "#F2F2F2";

/// How deep the Outline label style is: one 0.2 mm layer.
pub const OUTLINE_DEPTH: f64 = 0.2;

/// How wide a label is at capital height `h`: its icon, the gap after it and its text.
pub fn label_width(o: &BinOptions, label: &str, h: f64) -> f64 {
    let (icon, t) = crate::icons::split_icon(label, o.icon).unwrap_or((None, label));
    text_width(t, h) + icon.map_or(0.0, |i| h * (i.aspect() + if t.is_empty() { 0.0 } else { crate::icons::ICON_GAP }))
}

/// Where label text goes: for each compartment, back row first and left to right, the middle
/// of the part of its tab that can be seen from above (x, y) and that part's width and depth.
pub fn label_areas(o: &BinOptions) -> Vec<(f64, f64, f64, f64)> {
    let (x0, ow) = o.opening_x();
    let (y0, id) = o.inside_y();
    let back_wall = o.front_back_walls().1;
    let rows = o.div_y + 1;
    let cols = o.div_x + 1;
    let depth = id / rows as f64 - if rows > 1 { DIVIDER / 2.0 } else { 0.0 };
    let label = o.label_width(depth);
    let mut v = Vec::new();
    for c in o.compartments() {
        let hi = y0 + id * c.r1 as f64 / rows as f64 - if c.r1 < rows { DIVIDER / 2.0 } else { 0.0 };
        // the lip hangs over the back of the last row's tab
        let hidden = if c.r1 == rows && o.lip { (LIP.0 + LIP.2 - back_wall).max(0.0) } else { 0.0 };
        // under the tab's front edge the 45° underside leaves it thin: sunk text keeps its depth
        // plus the margin of tab under it
        let thin = if o.flush { o.text_height } else { 0.0 };
        let (front, back) = (hi - label + LABEL_MARGIN_Y + thin, hi - hidden - LABEL_MARGIN_Y);
        let lo_x = if c.c0 > 0 { o.divider_x(c.c0) + DIVIDER / 2.0 } else { x0 };
        let hi_x = if c.c1 < cols { o.divider_x(c.c1) - DIVIDER / 2.0 } else { x0 + ow };
        v.push(((lo_x + hi_x) / 2.0, (front + back) / 2.0, hi_x - lo_x - 2.0 * LABEL_MARGIN, back - front));
    }
    v
}

/// How deep a text is, in capital heights: more with descenders (g, p, y) under the line.
pub(crate) fn text_depth(s: &str) -> f64 {
    if descends(s) { 1.25 } else { 1.0 }
}

fn descends(s: &str) -> bool {
    s.chars().any(|c| "gjpqy,;()[]{}|".contains(c))
}

/// Capital height for one label: the size asked for, or as big as fits.
pub fn label_size(o: &BinOptions, text: &str, area_w: f64, area_d: f64) -> f64 {
    if o.text_size > 0.0 {
        return o.text_size;
    }
    let (_, t) = crate::icons::split_icon(text, o.icon).unwrap_or((None, text));
    let by_depth = area_d / text_depth(t);
    let by_width = area_w / label_width(o, text, 1.0).max(0.01);
    (by_depth.min(by_width).min(LABEL_TEXT_MAX) * 10.0).floor() / 10.0
}

pub(crate) fn cmd(command: &str, params: Value) -> Value {
    json!({"command": command, "params": params})
}

pub(crate) fn rrect(cx: f64, cy: f64, w: f64, d: f64, r: f64) -> Value {
    cmd(
        "sketch.rectangle.rounded",
        json!({"p0": [r4(cx - w / 2.0), r4(cy - d / 2.0)], "p1": [r4(cx + w / 2.0), r4(cy + d / 2.0)], "radius": r4(r)}),
    )
}

pub(crate) fn circle(x: f64, y: f64, d: f64) -> Value {
    cmd("sketch.circle.center", json!({"center": [r4(x), r4(y)], "diameter": d}))
}

pub(crate) fn sketch(out: &mut Vec<Value>, z: f64, name: &str, items: Vec<Value>) {
    out.push(cmd("sketch.create", json!({"plane": "XY", "offset": r4(z), "name": name})));
    out.extend(items);
    out.push(cmd("sketch.finish", json!({})));
}

pub(crate) enum Op<'a> {
    New(&'a str),
    Join(&'a str),
    Cut(&'a str),
}

/// `dir`: "negative" (down), "positive", or "" for the default.
pub(crate) fn extrude(sketch: &str, distance: f64, op: Op, taper: Option<f64>, dir: &str) -> Value {
    let mut p = json!({"sketch": sketch, "profiles": "all", "distance": r4(distance)});
    match op {
        Op::New(b) => {
            p["operation"] = json!("new");
            p["body_name"] = json!(b);
        }
        Op::Join(b) => {
            p["operation"] = json!("join");
            p["targets"] = json!([b]);
        }
        Op::Cut(b) => {
            p["operation"] = json!("cut");
            p["targets"] = json!([b]);
        }
    }
    if let Some(t) = taper {
        p["taper"] = json!(t);
    }
    if !dir.is_empty() {
        p["direction"] = json!(dir);
    }
    cmd("solid.extrude", p)
}

/// Hole positions along one axis inside a foot centred at `c` (width `pitch`): the 42 mm grid's
/// magnet spots, ±13 mm from each 42 mm cell centre counted from `origin`. A full foot gets two
/// per axis (four holes); a half-grid foot gets the one that lines up with a baseplate magnet.
/// A custom size has no 42 mm grid to line up with: two holes 8 mm in from the cell's edges
/// when there is room, otherwise one in the middle (bins and baseplates of the same size agree).
fn hole_axis(c: f64, origin: f64, pitch: f64) -> Vec<f64> {
    if pitch != PITCH && pitch != HALF_PITCH {
        let off = pitch / 2.0 - (PITCH / 2.0 - HOLE_OFFSET);
        return if off >= MAGNET_D { vec![c - off, c + off] } else { vec![c] };
    }
    let (lo, hi) = (c - pitch / 2.0 - origin, c + pitch / 2.0 - origin);
    let mut v = Vec::new();
    let mut k = (lo / PITCH).floor() as i64;
    while (k as f64) * PITCH < hi {
        for spot in [PITCH / 2.0 - HOLE_OFFSET, PITCH / 2.0 + HOLE_OFFSET] {
            let x = k as f64 * PITCH + spot;
            if x > lo && x < hi {
                v.push(origin + x);
            }
        }
        k += 1;
    }
    v
}

/// A skeletonized plate's pads: the wall left round the biggest hole in them (mm), and the
/// rounding of the cut's corners, as gridfinity-rebuilt has them.
pub(crate) const SKELETON_WALL: f64 = 2.0;
pub(crate) const SKELETON_R: f64 = 2.0;

/// The pad round each hole of a skeletonized plate: half its size (mm), the biggest hole's
/// radius (a magnet, or a screw's countersink) plus the wall.
pub(crate) fn skeleton_pad(magnets: bool, magnet_d: f64, screws: bool) -> f64 {
    let d = if magnets { magnet_d } else { 0.0 }.max(if screws { PLATE_SCREW_HEAD_D } else { 0.0 });
    d / 2.0 + SKELETON_WALL
}

/// The half-widths along X and Y of the cross a skeletonized plate cuts out under each pocket:
/// what the pads round the holes leave between them. The pads need four holes per pocket, so
/// the full grid or a custom size big enough for two holes a side.
pub fn skeleton_arms(pitch: [f64; 2], pad: f64) -> Result<[f64; 2], String> {
    let arm = |p: f64| -> Result<f64, String> {
        let off = if p == PITCH { HOLE_OFFSET } else if p == HALF_PITCH { 0.0 } else { p / 2.0 - (PITCH / 2.0 - HOLE_OFFSET) };
        let w = off - pad;
        if off < MAGNET_D || w < 3.0 {
            return Err("a skeletonized bottom needs four holes per pocket with room between them: use the 42 mm grid \
                (or a custom size of 42 mm or more), or choose Bottom \"Solid\"".into());
        }
        Ok(w)
    };
    Ok([arm(pitch[0])?, arm(pitch[1])?])
}

/// The cross cut out under a pocket centred at `c`, `half` its half-size (the pocket's bottom)
/// and `arm` its arms' half-widths: a closed line with its outer corners rounded.
pub(crate) fn skeleton_items(c: [f64; 2], half: [f64; 2], arm: [f64; 2]) -> Vec<Value> {
    let ([a, b], [wx, wy]) = (half, arm);
    let pts = [[a, -wy], [a, wy], [wx, wy], [wx, b], [-wx, b], [-wx, wy], [-a, wy], [-a, -wy], [-wx, -wy], [-wx, -b], [wx, -b], [wx, -wy]];
    let pts: Vec<Value> = pts.iter().map(|[x, y]| json!([r4(c[0] + x), r4(c[1] + y)])).collect();
    let id = |i: usize| if i == 0 { "l1.start".to_string() } else { format!("l{i}.end") };
    let outer: Vec<String> = [0, 1, 3, 4, 6, 7, 9, 10].iter().map(|&i| id(i)).collect();
    vec![cmd("sketch.line", json!({"points": pts, "closed": true})),
         cmd("sketch.fillet", json!({"points": outer, "radius": SKELETON_R}))]
}

/// A rectangular block of cells: its corner, cell counts and cell size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    pub corner: [f64; 2],
    pub nx: u32,
    pub ny: u32,
    pub pitch: [f64; 2],
}

/// Repeat the shapes drawn since the sketch began (or since the last pattern) as a grid:
/// `count` copies `spacing` apart along X and `count2` along Y, the drawn ones included. The
/// plugin turns this into `sketch.pattern.rectangular` with the ids of those shapes, so a
/// grid costs two host calls however many cells it has (a run may make only 256).
pub(crate) fn pattern(count: u32, spacing: f64, count2: u32, spacing2: f64) -> Option<Value> {
    (count * count2 > 1).then(|| cmd("@pattern", json!({"count": count, "spacing": r4(spacing), "count2": count2, "spacing2": r4(spacing2)})))
}

/// Rectangles side by side (x0, y0, x1, y1) as few blocks of equal ones, so each block can be
/// drawn as one pattern.
fn pocket_blocks(mut rects: Vec<[f64; 4]>) -> Vec<Block> {
    rects.sort_by(|a, b| (a[1], a[0]).partial_cmp(&(b[1], b[0])).expect("numbers"));
    let mut v = Vec::new();
    while let Some(&[x0, y0, x1, y1]) = rects.first() {
        let (w, d) = (x1 - x0, y1 - y0);
        let at = |c: u32, r: u32| {
            let (x, y) = (x0 + w * c as f64, y0 + d * r as f64);
            rects.iter().position(|q| q.iter().zip([x, y, x + w, y + d]).all(|(a, b)| (a - b).abs() < 1e-6))
        };
        let nx = (1..).find(|&c| at(c, 0).is_none()).expect("ends");
        let ny = (1..).find(|&r| (0..nx).any(|c| at(c, r).is_none())).expect("ends");
        let used: Vec<usize> = (0..ny).flat_map(|r| (0..nx).map(move |c| (c, r))).filter_map(|(c, r)| at(c, r)).collect();
        v.push(Block { corner: [x0, y0], nx, ny, pitch: [w, d] });
        rects = rects.into_iter().enumerate().filter(|(i, _)| !used.contains(i)).map(|(_, q)| q).collect();
    }
    v
}

/// One rounded rectangle per cell of `b`, `w` x `d` with radius `r`, centred in each cell.
pub(crate) fn block_rrects(b: Block, w: f64, d: f64, r: f64) -> Vec<Value> {
    let [px, py] = b.pitch;
    let mut v = vec![rrect(b.corner[0] + px / 2.0, b.corner[1] + py / 2.0, w, d, r)];
    v.extend(pattern(b.nx, px, b.ny, py));
    v
}

/// Hole positions along one axis for `n` cells from `corner`, grouped into runs `step` apart
/// (the 42 mm grid's two magnet spots per cell are two such runs).
fn hole_runs(corner: f64, n: u32, pitch: f64, grid_origin: f64) -> (f64, Vec<(f64, u32)>) {
    let step = if pitch == PITCH || pitch == HALF_PITCH { PITCH } else { pitch };
    let mut xs: Vec<f64> = (0..n).flat_map(|i| hole_axis(corner + pitch * i as f64 + pitch / 2.0, grid_origin, pitch)).collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut runs: Vec<(f64, u32)> = Vec::new();
    for x in xs {
        match runs.iter_mut().find(|(x0, k)| ((x - x0) - step * *k as f64).abs() < 1e-6) {
            Some(run) => run.1 += 1,
            None => runs.push((x, 1)),
        }
    }
    (step, runs)
}

/// Holes of diameter `dia` under every cell of `b` (see `hole_axis`), as a few patterns.
pub(crate) fn block_holes(b: Block, grid_origin: [f64; 2], dia: f64) -> Vec<Value> {
    let (sx, rx) = hole_runs(b.corner[0], b.nx, b.pitch[0], grid_origin[0]);
    let (sy, ry) = hole_runs(b.corner[1], b.ny, b.pitch[1], grid_origin[1]);
    let mut v = Vec::new();
    for &(x, kx) in &rx {
        for &(y, ky) in &ry {
            v.push(circle(x, y, dia));
            v.extend(pattern(kx, sx, ky, sy));
        }
    }
    v
}

/// Repeats body `body`, made under the first cell of `blk`, under its other cells; returns the
/// bodies, for commands that take them all (`@created`: the copies the pattern made).
fn repeat(out: &mut Vec<Value>, body: &str, blk: Block) -> Value {
    if blk.nx * blk.ny <= 1 {
        return json!([body]);
    }
    let [px, py] = blk.pitch;
    let mut p = json!({"bodies": [body], "dir1": [1, 0, 0], "count1": blk.nx, "spacing1": r4(px)});
    if blk.ny > 1 {
        p["dir2"] = json!([0, 1, 0]);
        p["count2"] = json!(blk.ny);
        p["spacing2"] = json!(r4(py));
    }
    if blk.nx == 1 {
        p = json!({"bodies": [body], "dir1": [0, 1, 0], "count1": blk.ny, "spacing1": r4(py)});
    }
    out.push(cmd("solid.pattern.rectangular", p));
    json!([body, "@created"])
}

/// Commands for one bin. Sketch names are prefixed with the body name so
/// several bins can live in one design.
///
/// The block with its lip, cavity and dividers comes first, while it is a simple shape; then
/// one foot, with its holes, is made as its own body, repeated under every cell and joined on.
pub fn bin_commands(o: &BinOptions) -> Vec<Value> {
    let b = o.name.as_str();
    let n = |s: &str| format!("{b} {s}");
    let mut out = Vec::new();
    let (a, m, c) = FOOT;
    let top = FOOT_TOP_R;
    let pitch = o.pitch;
    let [px, py] = pitch;
    let r_bottom = top - (a + c);
    // the feet's radius above the bottom chamfer (their sizes come with each block of feet)
    let r_mid = r_bottom + a;
    let foot_h = a + m + c;
    // the block reaches over any filler; the feet stay on the grid
    let (cx, cy, w, d) = o.outline();
    let grid = o.grid_corner();
    let height = UNIT_H * o.units;
    let block_top = height + if o.lip { LIP.0 + LIP.1 + LIP.2 - LIP_FLAT } else { 0.0 };
    let (wall, floor) = (o.wall(), o.floor());

    sketch(&mut out, foot_h, &n("Body"), o.shape(0.0, 0.0));
    out.push(extrude(&n("Body"), block_top - foot_h, Op::New(b), None, ""));

    // Cavity and stacking lip, cut from the top down.
    let tip = LIP.0 + LIP.2;
    let mut z;
    let hollow = !o.solid;
    // a solid bin filled lower than the walls gets the same walls and lip support as a hollow one
    let pocket = hollow || o.fill > 0.0;
    if o.lip {
        z = block_top;
        let d1 = LIP.2 - LIP_FLAT;
        let inset = LIP_FLAT;
        // With notches the slope is cut a cell at a time, which leaves a ridge between them, and
        // the straight part below it from the top down, so nothing is left across the inside.
        let notched = o.notched();
        sketch(&mut out, z, &n("Lip1"), o.lip_top(inset, 0.0, false));
        out.push(extrude(&n("Lip1"), d1, Op::Cut(b), Some(-45.0), "negative"));
        z -= d1;
        let inset = LIP.2;
        let above = if notched { d1 } else { 0.0 };
        sketch(&mut out, z + above, &n("Lip2"), o.shape(inset, 0.0));
        out.push(extrude(&n("Lip2"), LIP.1 + above, Op::Cut(b), None, "negative"));
        z -= LIP.1;
        sketch(&mut out, z, &n("Lip3"), o.shape(inset, 0.0));
        out.push(extrude(&n("Lip3"), LIP.0, Op::Cut(b), Some(-45.0), "negative"));
        z -= LIP.0;
        // Filled: the top is flat at the wall height, inside the lip.
        if pocket {
            sketch(&mut out, z, &n("Support1"), o.shape(tip, 0.0));
            out.push(extrude(&n("Support1"), LIP_SUPPORT, Op::Cut(b), None, "negative"));
            z -= LIP_SUPPORT;
            let slope = tip - wall;
            if slope > 0.0 {
                sketch(&mut out, z, &n("Support2"), o.shape(tip, 0.0));
                out.push(extrude(&n("Support2"), slope, Op::Cut(b), Some(45.0), "negative"));
                z -= slope;
            }
        }
    } else {
        z = height;
    }
    if pocket {
        let bottom = if hollow { floor } else { o.fill };
        sketch(&mut out, z, &n("Cavity"), o.shape(wall, 0.0));
        out.push(extrude(&n("Cavity"), z - bottom, Op::Cut(b), None, "negative"));
    }
    // Eco bins: where the feet stay solid under the floor, so dividers and scoops stand on
    // something (x0, y0, x1, y1).
    let mut keep = Vec::new();
    if hollow {

        let iw = w - 2.0 * wall;
        let x0 = cx - iw / 2.0;
        let (y0, id) = o.inside_y();
        // a front or back wall made flush with the lip: from just inside the wall as it is, up to
        // the top of the lip support, where the inside is flush with the lip anyway
        let (front_wall, back_wall) = o.front_back_walls();
        let (y_front, y_back) = (cy - d / 2.0 + wall, cy + d / 2.0 - wall);
        let lip_top = z + if o.lip { (LIP.0 + LIP.2 - wall).max(0.0) } else { 0.0 };
        // Scoops and label tabs: each compartment has a scoop along its front and a tab along
        // its back. Their profiles are drawn across Y on a YZ sketch at the left of a run of
        // compartments side by side and extruded right across the run: neighbours whose fronts
        // (or backs) line up, on the same floor, share one. With every grid cell a compartment
        // that is one run across the whole inside.
        let rows = o.div_y + 1;
        let cols = o.div_x + 1;
        let row = |k: u32| {
            let lo = y0 + id * k as f64 / rows as f64 + if k > 0 { DIVIDER / 2.0 } else { 0.0 };
            let hi = y0 + id * (k + 1) as f64 / rows as f64 - if k + 1 < rows { DIVIDER / 2.0 } else { 0.0 };
            (lo, hi)
        };
        // a grid line's place: the inside's sides (and front and back) at the ends, else the
        // middle of the divider there
        let col_x = |c: u32, past: f64| if c == 0 { x0 - past } else if c == cols { x0 + iw + past } else { o.divider_x(c) };
        let row_y = |k: u32| y0 + id * k as f64 / rows as f64;
        let depth = row(0).1 - row(0).0;
        let e = 0.01; // reach a little into the wall and floor, so the shapes join solidly
        let label = if o.label { o.label_width(depth) } else { 0.0 };
        let r = o.scoop_radius(depth, label);
        let comps = o.compartments();
        // a compartment made shallower stands on a raised floor
        let floor_of = |c: &Comp| if c.depth > 0.0 { (z - c.depth).max(floor) } else { floor };
        let mut trim = false;
        for c in comps.iter().filter(|c| floor_of(c) > floor) {
            // reaching a little into the walls and the floor: faces that only touch them make the
            // kernel's join fail
            let (xa, xb) = (col_x(c.c0, e), col_x(c.c1, e));
            let (ya, yb) = (row_y(c.r0) - if c.r0 == 0 { e } else { 0.0 }, row_y(c.r1) + if c.r1 == rows { e } else { 0.0 });
            out.push(cmd("solid.box", json!({"corner": [r4(xa), r4(ya), r4(floor - e)], "length": r4(xb - xa), "width": r4(yb - ya),
                "height": r4(floor_of(c) - floor + e), "operation": "join", "targets": [b]})));
            keep.push([xa, ya, xb, yb]);
            trim = true;
        }
        // (kind: 0 scoop, 1 front wall alone, 2 tab; row; floor) and the columns each covers
        let mut feats: Vec<((u8, u32, u64), Vec<(u32, u32)>)> = Vec::new();
        let mut add = |key: (u8, u32, u64), cs: (u32, u32)| match feats.iter_mut().find(|f| f.0 == key) {
            Some(f) => f.1.push(cs),
            None => feats.push((key, vec![cs])),
        };
        for c in &comps {
            let f = floor_of(c).to_bits();
            if r > 0.5 {
                add((0, c.r0, f), (c.c0, c.c1));
            }
            if label > 0.0 {
                add((2, c.r1 - 1, f), (c.c0, c.c1));
            }
        }
        if front_wall > wall && r <= 0.5 {
            // no scoop to carry it: the thickened front wall on its own
            add((1, 0, floor.to_bits()), (0, cols));
        }
        let mut runs: Vec<((u32, u32), Vec<(u8, u32, f64)>)> = Vec::new();
        for ((kind, k, f), mut spans) in feats {
            spans.sort();
            let mut merged: Vec<(u32, u32)> = Vec::new();
            for s in spans {
                match merged.last_mut() {
                    Some(m) if m.1 == s.0 => m.1 = s.1,
                    _ => merged.push(s),
                }
            }
            for m in merged {
                match runs.iter_mut().find(|run| run.0 == m) {
                    Some(run) => run.1.push((kind, k, f64::from_bits(f))),
                    None => runs.push((m, vec![(kind, k, f64::from_bits(f))])),
                }
            }
        }
        runs.sort_by_key(|run| run.0);
        let scooped = !runs.is_empty();
        for (i, ((c0, c1), mut items)) in runs.into_iter().enumerate() {
            items.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
            let mut profiles = Vec::new();
            for (kind, k, fl) in items {
                let pts = match kind {
                    0 => {
                        // a concave quarter circle, centre (yf + r, floor + r), from the floor up
                        // the wall, in straight steps (a true arc, tangent to floor and wall,
                        // makes the kernel's boolean fail), closed by lines just inside the wall
                        // and floor (in the front row, through a thickened front wall up to the lip)
                        let r = r.min(z - fl);
                        let yf = row(k).0;
                        let thick = k == 0 && front_wall > wall;
                        let back = if thick { y_front - e } else { yf - e };
                        let mut pts = vec![[back, fl - e]];
                        pts.extend((0..=SCOOP_STEPS).map(|i| {
                            let t = std::f64::consts::FRAC_PI_2 * (3.0 - i as f64 / SCOOP_STEPS as f64);
                            [yf + r + r * t.cos(), fl + r + r * t.sin()]
                        }));
                        if thick {
                            pts.extend([[yf, lip_top.max(fl + r)], [back, lip_top.max(fl + r)]]);
                        } else {
                            pts.push([yf - e, fl + r]);
                        }
                        keep.push([col_x(c0, 5.0), yf - 5.0, col_x(c1, 5.0), yf + r]);
                        pts
                    }
                    1 => vec![[y_front - e, floor - e], [y0, floor - e], [y0, lip_top], [y_front - e, lip_top]],
                    _ => {
                        let yb = row(k).1;
                        // in the back row, through a thickened back wall up to the lip
                        let thick = k + 1 == rows && back_wall > wall;
                        let back = if thick { y_back + e } else { yb + e };
                        // a 45° underside from the front edge back to the wall; in a bin too low
                        // for that it meets the floor first (or leaves less than 1 mm under the
                        // tab), and the tab stands on a block there. Sized for the planned
                        // height, like the scoop: a bin made taller in Parameters keeps the
                        // shape, its front just steeper
                        let room = o.sized_top() - fl;
                        let mut pts = if thick { vec![[back, lip_top], [yb, lip_top], [yb, z]] } else { vec![[back, z]] };
                        pts.push([yb - label, z]);
                        if label < room - 1.0 {
                            pts.push([if thick { yb } else { yb + e }, z - label - e]);
                            if thick {
                                pts.extend([[yb, fl - e], [back, fl - e]]);
                            }
                        } else {
                            pts.extend([[yb - label + room, fl - e], [back, fl - e]]);
                        }
                        pts
                    }
                };
                let pts: Vec<[f64; 2]> = pts.iter().map(|&[u, v]| [r4(u), r4(v)]).collect();
                profiles.push(cmd("sketch.line", json!({"points": pts, "closed": true})));
            }
            let name = if i == 0 { n("Scoops and labels") } else { n(&format!("Scoops and labels {}", i + 1)) };
            let (xa, xb) = (col_x(c0, e), col_x(c1, e));
            out.push(cmd("sketch.create", json!({"plane": "YZ", "offset": r4(xa), "name": name})));
            out.extend(profiles);
            out.push(cmd("sketch.finish", json!({})));
            out.push(extrude(&name, xb - xa, Op::Join(b), None, "positive"));
        }
        // their ends poke out a little through the rounded corners of the wall: trim the bin
        // back to its outline there (once, after the dividers, when more reaches past it)
        let late_trim = trim || !o.leave_out.is_empty();
        if scooped && !late_trim {
            trim_to_outline(&mut out, o, &n("Scoops trim"), floor - 2.0 * e, lip_top - floor + 4.0 * e);
        }

        // Dividers from the floor to just under the lip support, after the scoops: they cut
        // across them. Only between different compartments: a divider stops where a
        // compartment reaches across its line.
        let owner = |c: u32, r: u32| comps.iter().position(|q| (q.c0..q.c1).contains(&c) && (q.r0..q.r1).contains(&r));
        let runs_along = |n: u32, apart: &dyn Fn(u32) -> bool| {
            let mut v: Vec<(u32, u32)> = Vec::new();
            for i in 0..n {
                if apart(i) {
                    match v.last_mut() {
                        Some(last) if last.1 == i => last.1 = i + 1,
                        _ => v.push((i, i + 1)),
                    }
                }
            }
            v
        };
        let mut divided = false;
        for k in 1..cols {
            let x = o.divider_x(k) - DIVIDER / 2.0;
            for (ra, rb) in runs_along(rows, &|r| owner(k - 1, r) != owner(k, r)) {
                let (ya, yb) = (row_y(ra), row_y(rb));
                out.push(cmd("solid.box", json!({"corner": [r4(x), r4(ya), floor], "length": DIVIDER, "width": r4(yb - ya),
                    "height": r4(z - floor), "operation": "join", "targets": [b]})));
                keep.push([x, ya - 5.0, x + DIVIDER, yb + 5.0]);
                divided = true;
            }
        }
        for k in 1..rows {
            let y = row_y(k) - DIVIDER / 2.0;
            for (ca, cb) in runs_along(cols, &|c| owner(c, k - 1) != owner(c, k)) {
                let (xa, xb) = (col_x(ca, 0.0), col_x(cb, 0.0));
                out.push(cmd("solid.box", json!({"corner": [r4(xa), r4(y), floor], "length": r4(xb - xa), "width": DIVIDER,
                    "height": r4(z - floor), "operation": "join", "targets": [b]})));
                keep.push([col_x(ca, 5.0), y, col_x(cb, 5.0), y + DIVIDER]);
                divided = true;
            }
        }
        // a shaped bin's scoops, label tabs and dividers reach across its cells left out too, and
        // a raised floor's corners into the rounded corners of the wall
        if late_trim && (scooped || divided || trim) {
            trim_to_outline(&mut out, o, &n("Shape trim"), floor - 2.0 * e, lip_top.max(z) - floor + 4.0 * e);
        }
    }

    // Screw holes reach above the feet into the block: that part is cut now, while it is simple.
    if o.screws && SCREW_DEPTH > foot_h {
        sketch(&mut out, foot_h, &n("Screws above"), o.foot_blocks().into_iter().flat_map(|k| block_holes(k, grid, SCREW_D)).collect());
        out.push(extrude(&n("Screws above"), SCREW_DEPTH - foot_h, Op::Cut(b), None, "positive"));
    }

    // A foot under the first cell of each block of feet, with its holes, as a body of its own;
    // repeated under the block's other cells and joined to the bin.
    let blocks = o.foot_blocks();
    let named = |s: &str, k: usize| if k == 0 { n(s) } else { n(&format!("{s} {}", k + 1)) };
    for (k, blk) in blocks.iter().copied().enumerate() {
        let [px, py] = blk.pitch;
        let (sx_top, sy_top) = (px - 2.0 * o.clearance, py - 2.0 * o.clearance);
        let (sx_mid, sy_mid) = (sx_top - 2.0 * c, sy_top - 2.0 * c);
        let foot = named("Foot", k);
        let one = Block { nx: 1, ny: 1, ..blk };
        sketch(&mut out, foot_h, &named("Feet3", k), block_rrects(one, sx_top, sy_top, top));
        out.push(extrude(&named("Feet3", k), c, Op::New(&foot), Some(-45.0), "negative"));
        sketch(&mut out, a + m, &named("Feet2", k), block_rrects(one, sx_mid, sy_mid, r_mid));
        out.push(extrude(&named("Feet2", k), m, Op::Join(&foot), None, "negative"));
        sketch(&mut out, a, &named("Feet1", k), block_rrects(one, sx_mid, sy_mid, r_mid));
        out.push(extrude(&named("Feet1", k), a, Op::Join(&foot), Some(-45.0), "negative"));
        // Holes that are the same under every cell go into the foot; the half grid's alternate
        // between cells, so they are cut after the feet are joined.
        let same_holes = px != HALF_PITCH && py != HALF_PITCH;
        let holes = |out: &mut Vec<Value>, target: &str, blk: Block| {
            if o.magnets {
                sketch(out, 0.0, &named("Magnets", k), block_holes(blk, grid, o.magnet[0]));
                out.push(extrude(&named("Magnets", k), o.magnet[1], Op::Cut(target), None, "positive"));
            }
            if o.screws {
                sketch(out, 0.0, &named("Screws", k), block_holes(blk, grid, SCREW_D));
                out.push(extrude(&named("Screws", k), SCREW_DEPTH.min(foot_h), Op::Cut(target), None, "positive"));
            }
        };
        if same_holes {
            holes(&mut out, &foot, one);
        }
        // a foot under every cell, then all of them joined to the bin at once (see plate.rs on
        // why big bodies are changed as seldom as possible)
        let feet = repeat(&mut out, &foot, blk);
        if !same_holes {
            // the half grid's holes alternate between cells: cut into all the feet before joining
            let start = out.len();
            holes(&mut out, &foot, blk);
            for c in &mut out[start..] {
                if c["command"] == "solid.extrude" {
                    c["params"]["targets"] = feet.clone();
                }
            }
        }
        out.push(cmd("solid.combine", json!({"target": b, "tools": feet, "operation": "join"})));
    }
    // a shaped bin: no feet under the cells left out
    if !o.leave_out.is_empty() {
        let rects = o.leave_out.iter().map(|&[c, r]| {
            let (x, y) = (grid[0] + px * (c - 1) as f64, grid[1] + py * (r - 1) as f64);
            cmd("sketch.rectangle.two_point", json!({"p0": [r4(x), r4(y)], "p1": [r4(x + px), r4(y + py)]}))
        }).collect();
        sketch(&mut out, -1.0, &n("Cells left out"), rects);
        out.push(extrude(&n("Cells left out"), foot_h + 1.0, Op::Cut(b), None, "positive"));
    }

    if o.eco {
        // Hollow feet: the room inside each foot, ECO_WALL in from its outside and up through the
        // floor, made for one cell of each block of feet, repeated, and cut out of the bin at once.
        // Its walls go up straight, then lean out at 45° with the foot's top chamfer; with magnet
        // holes its bottom is raised over them.
        let s = ECO_WALL;
        let z0 = s + if o.magnets { o.magnet[1] } else { 0.0 };
        // where the inside starts to lean out: the same wall thickness across the chamfer
        let z1 = a + m + s * (std::f64::consts::PI / 8.0).tan();
        let named = |s: &str, k: usize| if k == 0 { n(s) } else { n(&format!("{s} {}", k + 1)) };
        for (k, blk) in o.foot_blocks().into_iter().enumerate() {
            let [px, py] = blk.pitch;
            let (sx_mid, sy_mid) = (px - 2.0 * o.clearance - 2.0 * c, py - 2.0 * o.clearance - 2.0 * c);
            let one = Block { nx: 1, ny: 1, ..blk };
            let pocket = named("Pocket", k);
            let size = |z: f64| {
                let g = (z - z1).max(0.0);
                (sx_mid - 2.0 * s + 2.0 * g, sy_mid - 2.0 * s + 2.0 * g, (r_mid - s).max(0.2) + g)
            };
            let profile = |out: &mut Vec<Value>, z: f64, name: &str| {
                let (pw, pd, pr) = size(z);
                sketch(out, z, &named(name, k), block_rrects(one, pw, pd, pr));
            };
            let mut op = Op::New(&pocket);
            if z0 < z1 {
                profile(&mut out, z0, "Pocket1");
                out.push(extrude(&named("Pocket1", k), z1 - z0, op, None, "positive"));
                op = Op::Join(&pocket);
            }
            let zs = z0.max(z1);
            profile(&mut out, zs, "Pocket2");
            out.push(extrude(&named("Pocket2", k), foot_h - zs, op, Some(45.0), "positive"));
            profile(&mut out, foot_h, "Pocket3");
            out.push(extrude(&named("Pocket3", k), floor - foot_h + 0.01, Op::Join(&pocket), None, "positive"));
            let pockets = repeat(&mut out, &pocket, blk);
            // under scoops and dividers the feet stay solid
            if !keep.is_empty() {
                let rects = keep.iter().map(|&[x0, y0, x1, y1]| cmd("sketch.rectangle.two_point",
                    json!({"p0": [r4(x0), r4(y0)], "p1": [r4(x1), r4(y1)]}))).collect();
                sketch(&mut out, -1.0, &named("Solid feet", k), rects);
                let mut cut = extrude(&named("Solid feet", k), floor + 2.0, Op::Cut(&pocket), None, "positive");
                cut["params"]["targets"] = pockets.clone();
                out.push(cut);
            }
            // a wall thicker than the feet's shell stands on solid feet: the pockets stop at its inside
            if wall > ECO_WALL {
                let edge = named("Solid edge", k);
                let mut items = o.shape(wall, 0.0);
                items.push(cmd("sketch.rectangle.two_point", json!({"p0": [r4(cx - w / 2.0 - 5.0), r4(cy - d / 2.0 - 5.0)], "p1": [r4(cx + w / 2.0 + 5.0), r4(cy + d / 2.0 + 5.0)]})));
                sketch(&mut out, -1.0, &edge, items);
                let mut cut = extrude(&edge, floor + 2.0, Op::Cut(&pocket), None, "positive");
                cut["params"]["targets"] = pockets.clone();
                cut["params"]["profiles"] = json!([{"point": [r4(cx - w / 2.0 - 2.5), r4(cy)]}]);
                out.push(cut);
            }
            out.push(cmd("solid.combine", json!({"target": b, "tools": pockets, "operation": "cut"})));
        }
    }

    // Label text on the tabs, standing up from them or sunk in flush, as a body of its own, so
    // it can be printed in another filament.
    if hollow && o.label && o.label_text.iter().any(|t| !t.trim().is_empty()) {
        let mut items = Vec::new();
        let (mut icon_items, mut icon_picks) = (Vec::new(), Vec::new());
        let cols = o.div_x + 1;
        for (i, (label, (x, y, aw, ad))) in o.label_text.iter().zip(label_areas(o)).enumerate() {
            let label = label.trim();
            if label.is_empty() {
                continue;
            }
            let h = label_size(o, label, aw, ad);
            let (icon, t) = crate::icons::split_icon(label, o.icon).unwrap_or((None, label));
            // the icon first, then the text, the two centred together; the icon is as tall as
            // the capitals, centred on them
            let mut x = x;
            if let Some(icon) = icon {
                let left = x - label_width(o, label, h) / 2.0;
                let cap_y = y - h / 2.0 + if descends(t) { 0.125 * h } else { 0.0 };
                let (it, picks) = crate::icons::icon_items(icon, left, cap_y, h);
                icon_items.extend(it);
                icon_picks.extend(picks);
                x = left + h * (icon.aspect() + crate::icons::ICON_GAP) + text_width(t, h) / 2.0;
            }
            if t.is_empty() {
                continue;
            }
            // the baseline sits so capitals (and descenders) are centred in the area
            let base = y - h / 2.0 + if descends(t) { 0.125 * h } else { 0.0 };
            // each label is a text parameter (the runner makes its name unique in the design), so
            // it can be changed in Parameters without running the plugin again
            let param = format!("Label_{}", i + 1);
            out.push(cmd("parameters.add", json!({"name": param, "expression": t, "unit": "text",
                "comment": format!("{b}: label of row {}, compartment {} (from the back, left to right)",
                    i as u32 / cols + 1, i as u32 % cols + 1)})));
            let mut text = json!({"text_expression": param, "at": [r4(x), r4(base)], "height": r4(h), "align": "center"});
            if !o.font.is_empty() {
                text["font"] = json!(o.font);
            }
            items.push(cmd("sketch.text", text));
        }
        // SolidCraft makes text extruded as a new body a body for each letter, and a label
        // changed later in Parameters would add letters as loose bodies. So the text joins a
        // small seed block beside the bin instead (pieces that touch nothing stay one body),
        // and the seed is cut away again: one label body, whatever the text becomes.
        let lz = if o.flush { z - o.text_height } else { z };
        let seed = |op: &str, grow: f64| cmd("solid.box", json!({"corner": [r4(o.origin[0] - 10.0 - grow), r4(o.origin[1] - 10.0 - grow), r4(lz - grow)],
            "length": r4(1.0 + 2.0 * grow), "width": r4(1.0 + 2.0 * grow), "height": r4(o.text_height + 2.0 * grow), "operation": op}));
        let mut first = seed("new", 0.0);
        first["params"]["body_name"] = json!(n("Label"));
        out.push(first);
        let dir = if o.flush { "negative" } else { "positive" };
        if !items.is_empty() {
            sketch(&mut out, z, &n("Label text"), items);
            out.push(extrude(&n("Label text"), o.text_height, Op::Join(&n("Label")), None, dir));
        }
        if !icon_items.is_empty() {
            // a nut's or washer's hole is a region of its own: only the icons' shapes are picked
            sketch(&mut out, z, &n("Label icons"), icon_items);
            let mut e = extrude(&n("Label icons"), o.text_height, Op::Join(&n("Label")), None, dir);
            e["params"]["profiles"] = json!(icon_picks.iter().map(|p| json!({"point": p})).collect::<Vec<_>>());
            out.push(e);
        }
        let mut cut = seed("cut", 0.5);
        cut["params"]["targets"] = json!([n("Label")]);
        out.push(cut);
        if o.flush {
            // sunk into the tab: cut its room out of the bin, keeping the text (engraved: not)
            out.push(cmd("solid.combine", json!({"target": b, "tools": [n("Label")], "operation": "cut", "keep_tools": !o.engraved})));
        }
        if !o.engraved {
            // a colour of its own, which a 3MF export carries to the slicer
            out.push(cmd("appearance.assign", json!({"bodies": [n("Label")], "color": LABEL_COLOUR})));
        }
    }
    if o.lid != Lid::None {
        lid_commands(&mut out, o);
    }
    out
}

/// Cut away what reaches out past the bin's outline, from `z` up `h`: the room between the
/// outline and a rectangle around it.
fn trim_to_outline(out: &mut Vec<Value>, o: &BinOptions, name: &str, z: f64, h: f64) {
    let (cx, cy, w, d) = o.outline();
    let mut items = o.shape(0.0, 0.0);
    items.push(cmd("sketch.rectangle.two_point", json!({"p0": [r4(cx - w / 2.0 - 5.0), r4(cy - d / 2.0 - 5.0)], "p1": [r4(cx + w / 2.0 + 5.0), r4(cy + d / 2.0 + 5.0)]})));
    sketch(out, z, name, items);
    let mut cut = extrude(name, h, Op::Cut(&o.name), None, "positive");
    cut["params"]["profiles"] = json!([{"point": [r4(cx - w / 2.0 - 2.5), r4(cy)]}]);
    out.push(cut);
}

/// The lid, beside the bin as it prints: a plug shaped like the inside of the stacking lip,
/// `lid_fit` smaller on each side, so it sits in the lip and holds by friction, and a plate that
/// rests on the top of the lip. Every slope is 45° or steeper, so it prints without supports. A
/// flat lid lies plate down with a hollow plug, a ring, on top. A stackable lid stands on its
/// solid plug, with a baseplate's grid on the plate, so other bins stand on it in place.
fn lid_commands(out: &mut Vec<Value>, o: &BinOptions) {
    let lid = format!("{} Lid", o.name);
    let n = |s: &str| format!("{lid} {s}");
    let w = o.outline().2;
    let f = o.lid_fit;
    let at = |inset: f64| o.shape(inset, w + LID_GAP);
    // the lip from its top down: 45° in to LIP.2, straight down LIP.1, 45° in by LIP.0
    let (slope, straight, low) = (LIP.2 - LIP_FLAT, LIP.1, LIP.0);
    let plug = low + straight + slope;
    // a flat lid is turned over to go on, which matters where its cells aren't the same both ways
    // (a shaped lid's outline isn't mirrored, so its notches aren't either)
    let flipped = o.lid == Lid::Flat && o.leave_out.is_empty();
    // the plug from the plate out, each part sketched where it starts
    let plug_from = |out: &mut Vec<Value>, z0: f64, dir: &str, first: Op| {
        let s = if dir == "positive" { 1.0 } else { -1.0 };
        if o.notched() {
            // room for the lip's notches: the straight part from the plate, then the slope round
            // it a cell at a time
            sketch(out, z0, &n("Plug2"), at(LIP.2 + f));
            out.push(extrude(&n("Plug2"), slope + straight, first, None, dir));
            sketch(out, z0, &n("Plug1"), o.lip_top(LIP_FLAT + f, w + LID_GAP, flipped));
            out.push(extrude(&n("Plug1"), slope, Op::Join(&lid), Some(-45.0), dir));
        } else {
            sketch(out, z0, &n("Plug1"), at(LIP_FLAT + f));
            out.push(extrude(&n("Plug1"), slope, first, Some(-45.0), dir));
            sketch(out, z0 + s * slope, &n("Plug2"), at(LIP.2 + f));
            out.push(extrude(&n("Plug2"), straight, Op::Join(&lid), None, dir));
        }
        sketch(out, z0 + s * (slope + straight), &n("Plug3"), at(LIP.2 + f));
        out.push(extrude(&n("Plug3"), low, Op::Join(&lid), Some(-45.0), dir));
    };
    if o.lid == Lid::Flat {
        sketch(out, 0.0, &n("Plate"), at(0.0));
        out.push(extrude(&n("Plate"), LID_PLATE, Op::New(&lid), None, "positive"));
        plug_from(out, LID_PLATE, "positive", Op::Join(&lid));
        // hollow: a ring LID_RING thick at the plug's tip
        sketch(out, LID_PLATE, &n("Hollow"), at(LIP.0 + LIP.2 + f + LID_RING));
        out.push(extrude(&n("Hollow"), plug + 0.1, Op::Cut(&lid), None, "positive"));
        return;
    }
    plug_from(out, plug, "negative", Op::New(&lid));
    // A grid on top: a baseplate's pocket over each cell, so a bin stands on the lid in place.
    // The lid is 2 x clearance narrower than a baseplate, so the pockets' tops would cut through its edge:
    // the grid stops LID_GRID_DROP lower, where the wall around them is LID_GRID_WALL thick.
    let (pa, pm, pc) = PLATE_PROFILE;
    let rim = PLATE_RIM;
    let depth = pa + pm + pc - rim;
    let drop = o.clearance - rim + LID_GRID_WALL;
    sketch(out, plug, &n("Plate"), at(0.0));
    out.push(extrude(&n("Plate"), LID_PLATE + depth - drop, Op::Join(&lid), None, "positive"));
    let grid = o.grid_corner();
    let cells = Block { corner: [grid[0] + w + LID_GAP, grid[1]], nx: o.nx, ny: o.ny, pitch: o.pitch };
    let [sx, sy] = o.pitch;
    let shapes = |inset: f64, r: f64| block_rrects(cells, sx - 2.0 * inset, sy - 2.0 * inset, r);
    let (r_top, r_mid) = (PLATE_R - rim, PLATE_R - pc);
    let top = plug + LID_PLATE + depth;
    sketch(out, top, &n("Grid1"), shapes(rim, r_top));
    out.push(extrude(&n("Grid1"), pc - rim, Op::Cut(&lid), Some(-45.0), "negative"));
    sketch(out, top - pc + rim, &n("Grid2"), shapes(pc, r_mid));
    out.push(extrude(&n("Grid2"), pm, Op::Cut(&lid), None, "negative"));
    sketch(out, top - pc + rim - pm, &n("Grid3"), shapes(pc, r_mid));
    out.push(extrude(&n("Grid3"), pa, Op::Cut(&lid), Some(-45.0), "negative"));
}

pub fn baseplate_commands(o: &BaseplateOptions) -> Vec<Value> {
    let mut out = Vec::new();
    crate::plate::piece_commands(&mut out, &baseplate_piece(o));
    out
}

/// The baseplate as one piece.
pub fn baseplate_piece(o: &BaseplateOptions) -> crate::plate::Piece {
    let (magnets, screws) = (o.magnets && !o.open, o.screws && !o.open);
    // the plate's corner (filler included) stays at the origin
    let corner = [o.origin[0] + o.filler[0], o.origin[1] + o.filler[2]];
    crate::plate::Piece {
        name: o.name.clone(),
        cells: Block { corner, nx: o.nx, ny: o.ny, pitch: o.pitch },
        h: crate::plate::plate_height(o.open, magnets, screws, o.magnet[1]),
        open: o.open,
        skeleton: o.skeleton,
        magnets,
        magnet: o.magnet,
        screws,
        grid_origin: corner,
        filler: o.filler,
        half_cells: o.half_cells,
        round: [true; 4],
        tabs: [false; 2],
        sockets: [false; 2],
        fit: crate::plate::CLEARANCE,
        make_cell: true,
        cuts: left_out_rects(o, corner),
        round_cuts: true,
    }
}

/// The rectangles that cut away a base plate's cells left out. A cut reaches past its cell where
/// there is nothing to keep beside it (the plate's edge, its filler, a cell also left out), so no
/// thin wall is left there.
fn left_out_rects(o: &BaseplateOptions, corner: [f64; 2]) -> Vec<[f64; 4]> {
    let [px, py] = o.pitch;
    let [fl, fr, ff, fb] = o.filler;
    let gone = |c: i64, r: i64| c < 1 || r < 1 || c > o.nx as i64 || r > o.ny as i64 || o.leave_out.contains(&[c as u32, r as u32]);
    o.leave_out.iter().map(|&[c, r]| {
        let (ci, ri) = (c as i64, r as i64);
        let reach = |outside: bool, edge: bool, filler: f64| if !outside { 0.0 } else if edge { filler + 0.5 } else { 0.5 };
        let (xa, ya) = (corner[0] + px * (c - 1) as f64, corner[1] + py * (r - 1) as f64);
        [xa - reach(gone(ci - 1, ri), c == 1, fl), ya - reach(gone(ci, ri - 1), r == 1, ff),
         xa + px + reach(gone(ci + 1, ri), c == o.nx, fr), ya + py + reach(gone(ci, ri + 1), r == o.ny, fb)]
    }).collect()
}

/// The commands with every `@pattern` written out as copies of the shapes it repeats: what
/// SolidCraft ends up drawing. For tests, and to compare with the Python reference.
pub fn expand(cmds: &[Value]) -> Vec<Value> {
    fn shifted(c: &Value, dx: f64, dy: f64) -> Value {
        let mut c = c.clone();
        let mv = |p: &mut Value| {
            let (x, y) = (p[0].as_f64().unwrap(), p[1].as_f64().unwrap());
            *p = json!([r4(x + dx), r4(y + dy)]);
        };
        let params = &mut c["params"];
        for k in ["p0", "p1", "center", "start", "end"] {
            if params.get(k).is_some() {
                mv(&mut params[k]);
            }
        }
        if let Some(Value::Array(pts)) = params.get_mut("points") {
            pts.iter_mut().for_each(mv);
        }
        c
    }
    let mut out = Vec::new();
    let mut since = 0;
    for c in cmds {
        match c["command"].as_str().unwrap() {
            "@pattern" => {
                let p = &c["params"];
                let shapes: Vec<Value> = out[since..].to_vec();
                let (n1, s1) = (p["count"].as_u64().unwrap(), p["spacing"].as_f64().unwrap());
                let (n2, s2) = (p["count2"].as_u64().unwrap(), p["spacing2"].as_f64().unwrap());
                for j in 0..n2 {
                    for i in 0..n1 {
                        if i + j > 0 {
                            out.extend(shapes.iter().map(|v| shifted(v, s1 * i as f64, s2 * j as f64)));
                        }
                    }
                }
                since = out.len();
            }
            "sketch.create" => {
                out.push(c.clone());
                since = out.len();
            }
            _ => out.push(c.clone()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bin(nx: u32, ny: u32, units: u32) -> BinOptions {
        BinOptions { nx, ny, pitch: [PITCH; 2], units: units as f64, sized_units: units as f64, magnets: true, magnet: MAGNET, screws: false, div_x: 1, div_y: 0, lip: true, lip_notches: false, solid: false, eco: false, fill: 0.0, scoop: 0.0, scoop_auto: false, label: false, label_w: LABEL_W, sticker: false,
            label_text: vec![], text_size: 0.0, text_height: 0.4, flush: false, engraved: false, outline: false, icon: None, font: String::new(), filler: [0.0; 4], wall: 0.0,
                     origin: [0.0, 0.0], name: "Bin".into(), lid: Lid::None, lid_fit: LID_FIT, leave_out: vec![], comps: vec![], clearance: CLEARANCE, half: [false; 2] }
    }

    fn circles(c: &[Value]) -> Vec<(f64, f64)> {
        let mut v: Vec<(f64, f64)> = c.iter().filter(|v| v["command"] == "sketch.circle.center")
            .map(|v| (v["params"]["center"][0].as_f64().unwrap(), v["params"]["center"][1].as_f64().unwrap())).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v
    }

    fn sketches(c: &[Value]) -> Vec<String> {
        c.iter().filter(|v| v["command"] == "sketch.create").map(|v| v["params"]["name"].as_str().unwrap().to_string()).collect()
    }

    fn body_pattern(c: &[Value]) -> Option<(u64, u64)> {
        c.iter().find(|v| v["command"] == "solid.pattern.rectangular").map(|v| {
            let p = &v["params"];
            (p["count1"].as_u64().unwrap(), p["count2"].as_u64().unwrap_or(1))
        })
    }

    // The shapes themselves were checked in SolidCraft: the volumes in gen/volumes.json match
    // the reference generator's to the micrometre. These tests pin the way they are built.

    #[test]
    fn filler_widens_the_bin_but_not_its_feet() {
        let o = BinOptions { filler: [10.0, 4.0, 0.0, 6.0], div_x: 0, ..bin(2, 1, 3) };
        let c = bin_commands(&o);
        // the block: 84 + 10 + 4 wide and 42 + 6 deep, less the gap, from the corner of the filler
        assert_eq!(c[1]["params"], json!({"p0": [0.25, 0.25], "p1": [97.75, 47.75], "radius": 3.75}));
        // the cavity follows it
        let cav = c.iter().position(|v| v["params"]["name"] == "Bin Cavity").unwrap();
        assert_eq!(c[cav + 1]["params"]["p0"], json!([1.2, 1.2]));
        // the first foot is still under the first cell of the grid, which starts past the filler
        let feet3 = c.iter().position(|v| v["params"]["name"] == "Bin Feet3").unwrap();
        assert_eq!(c[feet3 + 1]["params"]["p0"], json!([10.25, 0.25]));
        assert_eq!(body_pattern(&c), Some((2, 1)));
        // label text spans what the lip leaves open of the whole inside
        let l = BinOptions { label: true, ..o.clone() };
        let a = label_areas(&l);
        assert_eq!(a.len(), 1);
        assert!((a[0].0 - 49.0).abs() < 1e-9 && (a[0].2 - (97.5 - 2.0 * 2.6 - 2.0)).abs() < 1e-9);
    }

    #[test]
    fn compartments_look_the_same_width_under_the_lip() {
        // seen from above, between the lip and the dividers, every compartment (and its label
        // tab) is as wide as the others; without a lip, between the walls
        for lip in [true, false] {
            let o = BinOptions { div_x: 2, label: true, lip, ..bin(3, 1, 6) };
            let a = label_areas(&o);
            assert_eq!(a.len(), 3);
            assert!(a.iter().all(|t| (t.2 - a[1].2).abs() < 1e-9), "{lip}: {a:?}");
            let (x0, ow) = o.opening_x();
            assert!((x0 - if lip { 2.6 } else { 0.95 } - 0.25).abs() < 1e-9 && (ow - (125.5 - 2.0 * (x0 - 0.25))).abs() < 1e-9);
            let c = bin_commands(&o);
            let xs: Vec<f64> = c.iter().filter(|v| v["command"] == "solid.box" && v["params"]["length"] == json!(DIVIDER))
                .map(|v| v["params"]["corner"][0].as_f64().unwrap() + DIVIDER / 2.0).collect();
            assert_eq!(xs.len(), 2);
            assert!((xs[0] - o.divider_x(1)).abs() < 1e-3 && (xs[1] - o.divider_x(2)).abs() < 1e-3);
            assert!(((xs[0] - x0) - (x0 + ow - xs[1])).abs() < 1e-3 && ((xs[1] - xs[0]) - (xs[0] - x0) - DIVIDER / 2.0).abs() < 1e-3);
        }
    }

    #[test]
    fn front_and_back_walls_flush_with_the_lip() {
        let o = BinOptions { div_x: 0, ..bin(1, 2, 4) };
        assert_eq!(o.front_back_walls(), (WALL, WALL));
        // a scoop thickens the front, a tab for a sticker the back, both up to the lip's inside
        let s = BinOptions { scoop_auto: true, label: true, sticker: true, ..o.clone() };
        assert_eq!(s.front_back_walls(), (LIP.0 + LIP.2, LIP.0 + LIP.2));
        // a tab for printed text leaves the back alone; no lip, or a thicker wall, no change
        assert_eq!(BinOptions { sticker: false, ..s.clone() }.front_back_walls().1, WALL);
        assert_eq!(BinOptions { lip: false, ..s.clone() }.front_back_walls(), (WALL, WALL));
        assert_eq!(BinOptions { wall: 3.0, ..s.clone() }.front_back_walls(), (3.0, 3.0));
        // the lip no longer hides the back of the sticker's tab
        let a = label_areas(&s);
        let b = label_areas(&BinOptions { sticker: false, ..s.clone() });
        assert!(a[0].3 > b[0].3);
        // the scoop and tab profiles run through the thickened walls, from the walls as they are
        let c = bin_commands(&s);
        let lines: Vec<&Value> = c.iter().filter(|v| v["command"] == "sketch.line").collect();
        let ys = |v: &Value| v["params"]["points"].as_array().unwrap().iter().map(|p| p[0].as_f64().unwrap()).collect::<Vec<_>>();
        let min = ys(lines[0]).into_iter().fold(f64::MAX, f64::min);
        let max = ys(lines[1]).into_iter().fold(f64::MIN, f64::max);
        assert!((min - (0.25 + WALL - 0.01)).abs() < 1e-9 && (max - (84.0 - 0.25 - WALL + 0.01)).abs() < 1e-9, "{min} {max}");
    }

    #[test]
    fn thicker_wall_moves_the_inside_in() {
        let o = BinOptions { wall: 2.0, div_x: 0, ..bin(1, 1, 3) };
        let c = bin_commands(&o);
        let cav = c.iter().position(|v| v["params"]["name"] == "Bin Cavity").unwrap();
        assert_eq!(c[cav + 1]["params"]["p0"], json!([2.25, 2.25]));
        // the outside and the feet stay the same
        let d = bin_commands(&BinOptions { div_x: 0, ..bin(1, 1, 3) });
        assert_eq!(c[1], d[1]);
        let feet3 = |c: &[Value]| c[c.iter().position(|v| v["params"]["name"] == "Bin Feet3").unwrap() + 1].clone();
        assert_eq!(feet3(&c), feet3(&d));
        // a wall thicker than the lip: a ledge under the lip support instead of the slope
        let t = bin_commands(&BinOptions { wall: 4.0, ..o.clone() });
        assert!(!t.iter().any(|v| v["params"]["name"] == "Bin Support2"));
        assert!(c.iter().any(|v| v["params"]["name"] == "Bin Support2"));
        assert_eq!(inside_top(3.0, true, 4.0), 21.0 - LIP_SUPPORT);
        // eco bins keep their feet solid under a thick wall
        let e = bin_commands(&BinOptions { eco: true, ..o.clone() });
        assert!(e.iter().any(|v| v["params"]["name"] == "Bin Solid edge"));
        assert!(!bin_commands(&BinOptions { eco: true, wall: 0.0, ..o.clone() }).iter().any(|v| v["params"]["name"] == "Bin Solid edge"));
    }

    #[test]
    fn bin_is_block_then_one_foot_repeated() {
        let c = bin_commands(&bin(2, 1, 3));
        // body block from the top of the feet to 7u + lip (minus the flat)
        assert_eq!(c[0]["params"]["offset"], json!(4.75));
        assert_eq!(c[3]["params"]["distance"], json!(r4(21.0 + 4.4 - 0.3 - 4.75)));
        assert!(c.iter().any(|v| v["command"] == "solid.box"));
        // one foot, 41.5 square at the top, made as its own body with its four magnet holes
        let feet3 = c.iter().position(|v| v["params"]["name"] == "Bin Feet3").unwrap();
        assert_eq!(c[feet3 + 1]["params"]["p1"], json!([41.75, 41.75]));
        assert!(c.iter().any(|v| v["command"] == "solid.extrude" && v["params"]["body_name"] == "Bin Foot"));
        assert_eq!(circles(&c).len(), 4);
        // repeated 2 x 1 and all joined into the bin at once
        assert_eq!(body_pattern(&c), Some((2, 1)));
        let joins: Vec<_> = c.iter().filter(|v| v["command"] == "solid.combine").map(|v| v["params"].clone()).collect();
        assert_eq!(joins, vec![json!({"target": "Bin", "tools": ["Bin Foot", "@created"], "operation": "join"})]);
        // the cavity is cut before the foot exists
        let names = sketches(&c);
        let (cav, foot) = (names.iter().position(|n| n == "Bin Cavity").unwrap(), names.iter().position(|n| n == "Bin Feet3").unwrap());
        assert!(cav < foot);
    }

    #[test]
    fn lip_notches_cut_the_top_of_the_lip_a_cell_at_a_time() {
        let of = |f: &dyn Fn(&mut BinOptions)| {
            let mut o = bin(3, 2, 3);
            o.lip_notches = true;
            f(&mut o);
            o
        };
        // one pattern of 3 x 2 pockets, with the straight part under it cut from the top
        let c = bin_commands(&of(&|_| {}));
        let i = c.iter().position(|v| v["params"]["name"] == "Bin Lip1").unwrap();
        assert_eq!(c[i + 1]["params"], json!({"p0": [0.55, 0.55], "p1": [41.45, 41.45], "radius": 3.45}));
        assert_eq!((c[i + 2]["params"]["count"].as_u64(), c[i + 2]["params"]["count2"].as_u64()), (Some(3), Some(2)));
        let top = c[i]["params"]["offset"].clone();
        let lip2 = c.iter().position(|v| v["params"]["name"] == "Bin Lip2").unwrap();
        assert_eq!((&c[lip2]["params"]["offset"], c[lip2 + 3]["params"]["distance"].as_f64()), (&top, Some(3.4)));
        // one cell has no line to put them on, and no lip none either
        for f in [&(|o: &mut BinOptions| (o.nx, o.ny) = (1, 1)) as &dyn Fn(&mut BinOptions), &|o| o.lip = false] {
            let (with, mut o) = (of(f), of(f));
            o.lip_notches = false;
            assert_eq!(bin_commands(&with), bin_commands(&o));
        }
        // the half grid keeps 42 mm pockets, with 21 mm ones over the cells left over
        let half = of(&|o| { o.pitch = [HALF_PITCH; 2]; (o.nx, o.ny) = (3, 2) });
        assert_eq!(half.lip_pockets(), [[0.0, 0.0, 42.0, 42.0], [42.0, 0.0, 63.0, 42.0]]);
        assert_eq!(of(&|o| { (o.nx, o.ny) = (1, 1); o.half = [true, false] }).lip_pockets(), half.lip_pockets());
        // where a shape leaves no room for a 42 mm one, the 21 mm cells
        assert_eq!(of(&|o| { o.pitch = [HALF_PITCH; 2]; (o.nx, o.ny) = (2, 2); o.leave_out = vec![[2, 2]] }).lip_pockets(),
            [[0.0, 0.0, 21.0, 21.0], [21.0, 0.0, 42.0, 21.0], [0.0, 21.0, 21.0, 42.0]]);
        // the outer pockets reach over the filler
        assert_eq!(of(&|o| { (o.nx, o.ny) = (2, 1); o.filler = [5.0, 10.0, 0.0, 3.0] }).lip_pockets(),
            [[0.0, 0.0, 47.0, 45.0], [47.0, 0.0, 99.0, 45.0]]);
        // a flat lid is turned over to go on: its pockets are mirrored front to back
        let o = of(&|o| { (o.nx, o.ny) = (1, 1); o.half = [false, true] });
        let front = |v: Vec<Value>| r4(v[0]["params"]["p1"][1].as_f64().unwrap() - v[0]["params"]["p0"][1].as_f64().unwrap());
        assert_eq!((front(o.lip_top(0.3, 0.0, false)), front(o.lip_top(0.3, 0.0, true))), (40.9, 19.9));
        // equal ones are drawn together: 12 x 12 cells take one pattern
        assert_eq!(pocket_blocks(of(&|o| (o.nx, o.ny) = (12, 12)).lip_pockets()).len(), 1);
        assert_eq!(pocket_blocks(of(&|o| { (o.nx, o.ny) = (3, 3); o.leave_out = vec![[3, 3]] }).lip_pockets()).len(), 2);
    }

    #[test]
    fn half_grid_bin_has_one_magnet_per_foot_on_the_baseplate_spots() {
        let mut o = bin(2, 2, 3);
        o.pitch = [HALF_PITCH; 2];
        let c = bin_commands(&o);
        // the holes alternate between half cells, so they are cut into all the feet once they
        // are repeated, before they are joined
        let pat = c.iter().position(|v| v["command"] == "solid.pattern.rectangular").unwrap();
        let join = c.iter().position(|v| v["command"] == "solid.combine").unwrap();
        let magnets = c.iter().position(|v| v["params"]["name"] == "Bin Magnets").unwrap();
        assert!(pat < magnets && magnets < join);
        let cut = c.iter().find(|v| v["command"] == "solid.extrude" && v["params"]["sketch"] == "Bin Magnets").unwrap();
        assert_eq!(cut["params"]["targets"], json!(["Bin Foot", "@created"]));
        // a 2x2 half bin covers one 42 mm cell: the same four spots as a full 1x1 bin
        assert_eq!(circles(&expand(&c)), vec![(8.0, 8.0), (8.0, 34.0), (34.0, 8.0), (34.0, 34.0)]);
        // 41.5 mm outside, feet 20.5 mm at the top
        assert!(c.iter().any(|v| v["command"] == "sketch.rectangle.rounded" && v["params"]["p1"] == json!([41.75, 41.75])));
        assert!(c.iter().any(|v| v["command"] == "sketch.rectangle.rounded" && v["params"]["p1"] == json!([20.75, 20.75])));
    }

    #[test]
    fn solid_bin_has_no_cavity_or_dividers_but_keeps_lip_and_holes() {
        let mut o = bin(2, 1, 3);
        o.solid = true;
        let c = bin_commands(&o);
        let names = sketches(&c);
        assert!(names.iter().any(|n| n.ends_with("Lip3")));
        assert!(!names.iter().any(|n| n.ends_with("Cavity") || n.ends_with("Support1")));
        assert!(!c.iter().any(|v| v["command"] == "solid.box"));
        assert_eq!(circles(&c).len(), 4);
        o.lip = false;
        let cuts: Vec<_> = bin_commands(&o).into_iter().filter(|v| v["command"] == "solid.extrude" && v["params"]["operation"] == "cut").collect();
        assert!(cuts.iter().all(|v| v["params"]["sketch"].as_str().unwrap().ends_with("Magnets")));
    }

    #[test]
    fn eco_bin_has_thin_walls_and_hollow_feet_cut_out_at_once() {
        let mut o = bin(2, 2, 3);
        o.eco = true;
        o.magnets = false;
        o.div_x = 0;
        let c = bin_commands(&o);
        let sk = |name: &str| c.iter().find(|v| v["command"] == "sketch.create" && v["params"]["name"] == format!("Bin {name}")).unwrap().clone();
        let at = |name: &str| sk(name)["params"]["offset"].as_f64().unwrap();
        // the floor 0.8 mm over the feet, the walls 0.8 mm
        let cav = c.iter().find(|v| v["command"] == "solid.extrude" && v["params"]["sketch"] == "Bin Cavity").unwrap();
        assert!((at("Cavity") - cav["params"]["distance"].as_f64().unwrap() - 5.55).abs() < 1e-9);
        let rect = c.iter().skip_while(|v| v["params"]["name"] != "Bin Cavity").nth(1).unwrap();
        assert!((rect["params"]["p1"][0].as_f64().unwrap() - rect["params"]["p0"][0].as_f64().unwrap() - (83.5 - 1.6)).abs() < 1e-9);
        // one pocket: straight from 0.8 mm, then out at 45°, then through the floor
        assert_eq!((at("Pocket1"), at("Pocket2"), at("Pocket3")), (0.8, r4(2.6 + 0.8 * (std::f64::consts::PI / 8.0).tan()), 4.75));
        assert_eq!(body_pattern(&c), Some((2, 2)));
        let last_cut = c.iter().rev().find(|v| v["command"] == "solid.combine").unwrap();
        assert_eq!(last_cut["params"], json!({"target": "Bin", "tools": ["Bin Pocket", "@created"], "operation": "cut"}));
        assert!(!sketches(&c).iter().any(|n| n.ends_with("Solid feet")));

        // magnet holes: the pocket starts over them, at once leaning out
        o.magnets = true;
        let c = bin_commands(&o);
        assert!(!sketches(&c).iter().any(|n| n.ends_with("Pocket1")));
        let p2 = c.iter().find(|v| v["command"] == "sketch.create" && v["params"]["name"] == "Bin Pocket2").unwrap();
        assert_eq!(p2["params"]["offset"], json!(3.2));

        // the feet stay solid under dividers and scoops
        o.div_x = 1;
        o.scoop = 10.0;
        let c = bin_commands(&o);
        let i = c.iter().position(|v| v["command"] == "sketch.create" && v["params"]["name"] == "Bin Solid feet").unwrap();
        assert_eq!(c[i + 1..].iter().take_while(|v| v["command"] != "sketch.finish").count(), 2);
    }

    #[test]
    fn screw_holes_are_cut_in_two_parts() {
        let mut o = bin(1, 1, 3);
        o.screws = true;
        let c = bin_commands(&o);
        let depth = |name: &str| c.iter().find(|v| v["command"] == "solid.extrude" && v["params"]["sketch"] == name).unwrap()["params"]["distance"].as_f64().unwrap();
        // 4.75 in the foot and 1.25 in the block above it: 6 mm, as before
        assert!((depth("Bin Screws") + depth("Bin Screws above") - SCREW_DEPTH).abs() < 1e-9);
    }

    #[test]
    fn full_grid_holes_unchanged() {
        assert_eq!(hole_axis(21.0, 0.0, PITCH), vec![8.0, 34.0]);
        assert_eq!(hole_axis(10.5, 0.0, HALF_PITCH), vec![8.0]);
        assert_eq!(hole_axis(31.5, 0.0, HALF_PITCH), vec![34.0]);
        assert_eq!(hole_axis(52.5, 0.0, HALF_PITCH), vec![50.0]);
    }

    #[test]
    fn holes_over_many_cells_are_a_few_patterns() {
        // 12 x 12 full cells: 576 magnet holes, drawn as 4 circles and 4 patterns
        let b = Block { corner: [0.0, 0.0], nx: 12, ny: 12, pitch: [PITCH; 2] };
        let h = block_holes(b, [0.0, 0.0], MAGNET_D);
        assert_eq!(h.len(), 8);
        assert_eq!(circles(&expand(&[vec![cmd("sketch.create", json!({}))], h].concat())).len(), 576);
        // half grid: one hole per cell, still on the 42 mm grid's spots
        let b = Block { corner: [0.0, 0.0], nx: 3, ny: 1, pitch: [HALF_PITCH; 2] };
        let got = circles(&expand(&[vec![cmd("sketch.create", json!({}))], block_holes(b, [0.0, 0.0], MAGNET_D)].concat()));
        assert_eq!(got, vec![(8.0, 8.0), (34.0, 8.0), (50.0, 8.0)]);
    }

    #[test]
    fn custom_size_bin_and_baseplate_agree() {
        // 40 x 25 mm cells: two holes 8 mm in from the edges along X, one in the middle along Y
        let mut o = bin(1, 1, 3);
        o.pitch = [40.0, 25.0];
        let c = bin_commands(&o);
        assert_eq!(circles(&c), vec![(8.0, 12.5), (32.0, 12.5)]);
        // outside 39.5 x 24.5, feet the same at the top
        assert!(c.iter().any(|v| v["command"] == "sketch.rectangle.rounded" && v["params"]["p1"] == json!([39.75, 24.75])));
        let p = BaseplateOptions { nx: 1, ny: 1, pitch: [40.0, 25.0], open: false, skeleton: false, magnets: true, magnet: MAGNET, screws: false, filler: [0.0; 4], half_cells: false, origin: [0.0, 0.0], name: "Plate".into(), leave_out: vec![] };
        let pc = baseplate_commands(&p);
        let magnets = |c: &[Value]| -> Vec<Value> { c.iter().filter(|v| v["params"]["diameter"] == json!(MAGNET_D)).cloned().collect() };
        assert_eq!(circles(&magnets(&pc)), circles(&c));
        // a 42 mm "custom" size is just the full grid
        assert_eq!(hole_axis(21.0, 0.0, 42.0), vec![8.0, 34.0]);
        assert_eq!(hole_axis(15.0, 0.0, 30.0), vec![8.0, 22.0]);
        assert_eq!(hole_axis(7.5, 0.0, 15.0), vec![7.5]);
    }

    #[test]
    fn skeletonized_plate_cuts_a_cross_under_each_pocket_leaving_pads() {
        let pad = skeleton_pad(true, MAGNET_D, false);
        assert_eq!(pad, 3.25 + SKELETON_WALL);
        // the arms reach to 13 - 5.25 from the middle, as gridfinity-rebuilt's cutter does
        assert_eq!(skeleton_arms([PITCH; 2], pad).unwrap(), [7.75, 7.75]);
        assert!(skeleton_arms([HALF_PITCH; 2], pad).is_err());
        assert!(skeleton_arms([30.0, 42.0], pad).is_err());
        let o = BaseplateOptions { nx: 2, ny: 1, pitch: [PITCH; 2], open: false, skeleton: true, magnets: true, magnet: MAGNET, screws: false,
                                   filler: [0.0; 4], half_cells: false, origin: [0.0, 0.0], name: "P".into(), leave_out: vec![] };
        let c = baseplate_commands(&o);
        let cut: Vec<&Value> = c.iter().filter(|v| v["command"] == "sketch.create" && v["params"]["name"] == "P Skeleton").collect();
        assert_eq!(cut.len(), 1, "one cross, in the first cell, patterned with it");
        let line = c.iter().find(|v| v["command"] == "sketch.line" && v["params"]["points"].as_array().unwrap().len() == 12).unwrap();
        // the cross spans the pocket's bottom, 0.4 mm in: 42 - 2 x (0.7 + 2.15 + 0.4)
        let xs: Vec<f64> = line["params"]["points"].as_array().unwrap().iter().map(|p| p[0].as_f64().unwrap()).collect();
        let span = xs.iter().cloned().fold(f64::MIN, f64::max) - xs.iter().cloned().fold(f64::MAX, f64::min);
        assert!((span - 35.5).abs() < 1e-9, "{span}");
    }

    #[test]
    fn baseplate_is_one_cell_repeated_with_rounded_corners() {
        let c = baseplate_commands(&BaseplateOptions { nx: 3, ny: 2, pitch: [PITCH; 2], open: false, skeleton: false, magnets: false, magnet: MAGNET, screws: false, filler: [0.0; 4], half_cells: false, origin: [0.0, 0.0], name: "Plate".into(), leave_out: vec![] });
        let pockets = c.iter().filter(|v| v["command"] == "sketch.rectangle.rounded" && v["params"]["radius"] == json!(3.95)).count();
        assert_eq!(pockets, 1);
        // a row of 3, then 2 rows
        let pats: Vec<_> = c.iter().filter(|v| v["command"] == "solid.pattern.rectangular").map(|v| v["params"]["count1"].clone()).collect();
        assert_eq!(pats, vec![json!(3), json!(2)]);
        // two corners cut on the front row, two on the back row, before the rows are joined (once)
        let cut = |name: &str| c.iter().find(|v| v["command"] == "solid.extrude" && v["params"]["sketch"] == name).unwrap().clone();
        assert_eq!(cut("Plate Corners front")["params"]["profiles"].as_array().unwrap().len(), 2);
        assert_eq!(cut("Plate Corners back")["params"]["targets"], json!(["@last"]));
        let joins: Vec<_> = c.iter().enumerate().filter(|(_, v)| v["command"] == "solid.combine").map(|(i, _)| i).collect();
        assert_eq!(joins.len(), 2);
        assert_eq!(*joins.last().unwrap(), c.len() - 1);
    }

    #[test]
    fn the_biggest_sizes_stay_within_256_calls() {
        let mut o = bin(24, 24, 20);
        o.pitch = [HALF_PITCH; 2];
        o.screws = true;
        o.div_x = 10;
        o.div_y = 10;
        assert!(bin_commands(&o).len() < 100);
        let p = BaseplateOptions { nx: 24, ny: 24, pitch: [HALF_PITCH; 2], open: false, skeleton: false, magnets: true, magnet: MAGNET, screws: false, filler: [0.0; 4], half_cells: false, origin: [0.0, 0.0], name: "P".into(), leave_out: vec![] };
        assert!(baseplate_commands(&p).len() < 100);
    }
}
