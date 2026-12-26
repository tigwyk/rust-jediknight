//! The in-game status bar: the two corner panels, the four meters and the numbers.
//!
//! Every piece of the layout comes from the data, not from this file:
//!
//! - the panels are `statusLeft.bm` / `statusRight.bm`, which carry their own size;
//! - each meter (`stHealth`, `stShield`, `stFrc`, `stBat`, `stFieldLite`) carries its own
//!   offset inside its panel in the `.bm` header (`xPos`/`yPos`) and its own frame count
//!   (`numMips`), one cell per depletion step;
//! - the number offsets `(13,35)` health, `(23,43) shields`, `(13,19) ammo` and the frame
//!   formulas are the ones the engine's HUD uses (`jkHud_Draw`): health and force deplete
//!   with the value, battery fills with it, shields deplete.
//!
//! `SITHBIN_NUMBINS` is 200, and the force pool is 0..400.

use crate::bm;
use crate::gob;
use crate::sft;
use crate::ui::Canvas;

/// The retail status bar is drawn at `hud_scale` 2 by default, so the 59x60 corner panel
/// covers 118x120 of a 640x480 screen.
pub const HUD_SCALE: i32 = 2;

/// One status value, as the HUD shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hud {
    pub health: i32,
    pub max_health: i32,
    /// 0..=200 (`SITHBIN_NUMBINS`).
    pub shields: i32,
    /// 0..=200.
    pub battery: i32,
    /// 0..=400.
    pub force: i32,
    /// Weapon ammo; `-999` is the engine's "no ammo" marker, drawn as `:::`.
    pub ammo: i32,
    /// The field light is a two-frame toggle, not a meter.
    pub field_light: bool,
    /// `jkSetSuperFlags(2)`: the shield and health numbers draw in `ArmorNumsSuper.sft` instead of
    /// their own fonts (`jkHud_Draw` `0x407c10:164-168`, `188-192`). No shipped script sets it.
    pub super_shields: bool,
    /// The reticle draws only from the POV camera on a living player (`jkHud_Draw` `00407c10:222`:
    /// camera type 1, the player's thing without `0x200`).
    pub crosshair: bool,
    /// `jkSetSuperFlags(4)`, the crossbow's charge (`cog_pow_crossbow.cog`): the force meter gives
    /// way to `stFrcSuper.bm`'s one frame (`jkHud_Draw` `0x407c10:140-155`).
    pub force_surge: bool,
    /// `jkSetSuperFlags(1)`, the `power` pickup (`cog_pow_power.cog`): the ammo number draws in
    /// `AmoNumsSuper.sft` (`jkHud_Draw` `0x407c10:204-210`).
    pub super_ammo: bool,
    /// The force target's marker (`jkHud_Draw` `00407c10:246`): `None` while no Cog holds a target.
    pub target: Option<TargetMarker>,
    /// The item in hand, by its `misc\items.dat` name (`bryar_pistol`), and how many of
    /// it the player carries. `None` hides the item panel, as an empty inventory does.
    pub item: Option<String>,
    pub item_count: i32,
    /// The items listed down the right-hand scroll strip, in inventory order.
    pub carried: Vec<(String, i32)>,
}

impl Default for Hud {
    fn default() -> Self {
        Self {
            health: 100,
            max_health: 100,
            shields: 100,
            battery: 100,
            force: 200,
            ammo: 50,
            field_light: false,
            super_shields: false,
            crosshair: true,
            force_surge: false,
            super_ammo: false,
            target: None,
            // Weapons have no icon in `ui\bm\` (their readout is the ammo counter); the
            // bottom panel is for inventory items like keys and bacta tanks.
            item: None,
            item_count: 0,
            carried: Vec::new(),
        }
    }
}

/// The force target's marker, as `jkHud_Draw` (`00407c10:246-273`) draws it: where the target's
/// position lands on the canvas, the radius of each of its three circles, and the palette index of
/// each, in the order `jkSetTargetColors` gave them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetMarker {
    pub x: i32,
    pub y: i32,
    pub radii: [i32; 3],
    pub colors: [u8; 3],
}

/// One record of `misc\items.dat`: the inventory's own list of bins.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemDef {
    pub name: String,
    pub id: i32,
    /// The `min` column: `sithInventory_ChangeInventory`/`SetInventory` clamp to it.
    pub min: i32,
    pub max: i32,
    /// The flags column, as the file spells it (`weapon`, `force`, …). `jkHudInv_ItemDatLoad` parses
    /// it through a keyword table into the bit word `sithInventory_RegisterType` stores, so keeping
    /// the words is lossless and needs no transcription of that table.
    pub flags: String,
    /// `jkHudInv_ItemDatLoad`'s `cog <path>` pair: the script a bin runs. The engine loads it and
    /// marks the type with bit 0x40, which is what makes a weapon or force power answer `autoselect:`.
    pub cog: Option<String>,
}

impl ItemDef {
    /// The icon bitmap for this item: `ui\bm\ic<first five characters><8|16>.bm`. The
    /// engine builds that name with `sprintf("ic%.5s%d.bm", name, bpp)`, so the file names
    /// are derived from the item names and not the other way round.
    pub fn icon(&self, bits: u32) -> String {
        let head: String = self.name.chars().take(5).collect();
        format!("ui\\bm\\ic{head}{bits}.bm")
    }
}

/// The items a player carries, from the inventory bins in `misc\items.dat`'s own order.
///
/// The list down the right of the status bar is this: every bin with a count, named the way the
/// table names it. Nothing filled it before, so the panel was blank however much the player held.
pub fn carried(inv: &std::collections::BTreeMap<i32, f32>, defs: &[ItemDef]) -> Vec<(String, i32)> {
    defs.iter()
        .filter_map(|def| {
            let count = inv.get(&def.id).copied().unwrap_or(0.0).round() as i32;
            (count > 0).then(|| (def.name.clone(), count))
        })
        .collect()
}

/// Parse `misc\items.dat`: `name id min max flags [args]` per line, `#` comments.
pub fn items(text: &str) -> Vec<ItemDef> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let rest: Vec<&str> = line.split_whitespace().collect();
        let (Some(name), Some(id), Some(max)) = (rest.first(), rest.get(1), rest.get(3)) else {
            continue;
        };
        let min = rest.get(2).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        // `max` is an integer in most rows but a decimal in the force ones (`f_jump … 4.0 0x108
        // cog=force_jump.cog`), and an integer-only parse silently dropped every force power: 41 rows
        // name a cog, only 24 reached the map, and bin 21 was among the missing.
        let (Ok(id), Ok(max)) = (id.parse::<i32>(), max.parse::<f32>()) else { continue };
        let max = max.round() as i32;
        // `jkHudInv_ItemDatLoad`: name id min max flags, then `key=value` words, where
        // `cog=<path>` names that bin's script.
        let flags = rest.get(4).copied().unwrap_or("").to_string();
        let cog = rest.get(5..).unwrap_or(&[]).iter().find_map(|word| {
            let (key, value) = word.split_once('=')?;
            key.eq_ignore_ascii_case("cog").then(|| value.to_string())
        });
        out.push(ItemDef { name: name.to_string(), id, min: min.round() as i32, max, flags, cog });
    }
    out
}

/// Which corner a bitmap is drawn in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Left,
    Right,
}

/// One bitmap piece of the bar.
struct Piece {
    name: &'static str,
    panel: Panel,
    /// 0..=400 clamp and the axis the frame count follows.
    kind: Kind,
}

#[derive(Clone, Copy)]
enum Kind {
    Panel,
    /// Health-style: `mip = (numMips-1) * (max-cur)/max`.
    Deplete,
    /// Battery: `mip = cur * (numMips-1) / 200`.
    Fill,
    /// A two-frame toggle (field light).
    Toggle,
}

const PIECES: &[Piece] = &[
    Piece { name: "ui\\bm\\statusLeft.bm", panel: Panel::Left, kind: Kind::Panel },
    Piece { name: "ui\\bm\\statusRight.bm", panel: Panel::Right, kind: Kind::Panel },
    Piece { name: "ui\\bm\\stShield.bm", panel: Panel::Left, kind: Kind::Deplete },
    Piece { name: "ui\\bm\\stHealth.bm", panel: Panel::Left, kind: Kind::Deplete },
    Piece { name: "ui\\bm\\stFrc.bm", panel: Panel::Right, kind: Kind::Deplete },
    Piece { name: "ui\\bm\\stBat.bm", panel: Panel::Right, kind: Kind::Fill },
    Piece { name: "ui\\bm\\stFieldLite.bm", panel: Panel::Right, kind: Kind::Toggle },
];

/// Where the numbers sit inside their panel, and which font draws them.
const NUMBERS: &[(&str, Panel, i32, i32)] = &[
    ("ui\\sft\\helthnum.sft", Panel::Left, 13, 35),
    ("ui\\sft\\armornum.sft", Panel::Left, 23, 43),
    ("ui\\sft\\amonums.sft", Panel::Right, 13, 19),
];

/// The font one of the three numbers draws in: its own, unless a super word swaps it, as
/// `jkHud_Draw` does. `index` is `NUMBERS`' order.
fn number_font(index: usize, hud: &Hud) -> &'static str {
    match (index, hud.super_shields, hud.super_ammo) {
        (0 | 1, true, _) => "ui\\sft\\armornumsuper.sft",
        (2, _, true) => "ui\\sft\\amonumssuper.sft",
        _ => NUMBERS[index].0,
    }
}

/// Draw a script's message line across the top of the canvas, centred.
///
/// `jkStringOutput` puts a line in the message area for a few seconds; the engine draws it with the
/// medium HUD font over a shadow so it reads against any backdrop. Both are drawn here — the shadow
/// first, one pixel down and right.
pub fn draw_message(canvas: &mut Canvas, font: &sft::Font, palette: &[[u8; 3]; 256], text: &str) {
    if text.is_empty() || font.height == 0 {
        return;
    }
    let width: i32 = text.chars().map(|ch| font.glyph(ch).map(|(_, w)| w as i32).unwrap_or(0)).sum();
    let x = (canvas.width as i32 - width * MESSAGE_SCALE) / 2;
    let y = 12;
    let mut shadow = [[0u8; 3]; 256];
    shadow[0] = [0, 0, 0];
    canvas.draw_text_palette(font, x + 1, y + 1, text, &shadow, MESSAGE_SCALE);
    canvas.draw_text_palette(font, x, y, text, palette, MESSAGE_SCALE);
}

/// The message line's draw scale, so it reads at 640x480 without covering the view.
const MESSAGE_SCALE: i32 = 2;

/// Draw the status bar onto a canvas `width` wide: the two panels at the screen's corners
/// with the meters and numbers inside them.
pub fn draw(canvas: &mut Canvas, gobs: &gob::GobSet, palette: &[[u8; 3]; 256], hud: &Hud) {
    draw_selected(canvas, gobs, palette, hud, None, false);
}

/// The status bar, with the carried strip's selection lit: `selected` indexes `hud.carried`,
/// and `open` is the inventory's own mode (a frame round the strip, as the inventory screen does).
///
/// Separate from `draw` so the selection can be checked without a screen: the canvas is pixels,
/// and a gate can count them.
pub fn draw_selected(
    canvas: &mut Canvas,
    gobs: &gob::GobSet,
    palette: &[[u8; 3]; 256],
    hud: &Hud,
    selected: Option<usize>,
    open: bool,
) {
    // The scroll strip runs down the right edge underneath the status panel, so it is
    // drawn first.
    draw_carried(canvas, gobs, palette, hud, selected, open);
    let (mut left_y, mut right_x, mut right_y) = (0, 0, 0);
    // Panels first: the meters are positioned relative to them.
    for piece in PIECES.iter().filter(|p| matches!(p.kind, Kind::Panel)) {
        let Some(file) = load(gobs, piece.name) else { continue };
        let Some(cell) = file.cells.first() else { continue };
        let x = match piece.panel {
            Panel::Left => 0,
            Panel::Right => canvas.width as i32 - cell.width as i32 * HUD_SCALE,
        };
        // Both corners are anchored to the **bottom** of the screen, as the engine does:
        // `jkHud_leftBlitY = Video_format.height - HUD_SCALED(panel height)` and the same for the
        // right panel (`jkHud.c:147`, `jkHud.c:151`). They were drawn at `y = 0`, which put the whole
        // status bar along the top.
        let y = canvas.height as i32 - cell.height as i32 * HUD_SCALE;
        match piece.panel {
            Panel::Left => left_y = y,
            Panel::Right => {
                right_x = x;
                right_y = y;
            }
        }
        canvas.blit_indexed([x, y], cell.width, cell.height, &cell.pixels, palette, HUD_SCALE);
    }
    let origin = |panel: Panel| -> (i32, i32) {
        match panel {
            Panel::Left => (0, left_y),
            Panel::Right => (right_x, right_y),
        }
    };

    for piece in PIECES.iter().filter(|p| !matches!(p.kind, Kind::Panel)) {
        let Some(file) = load(gobs, piece.name) else { continue };
        if file.cells.is_empty() {
            continue;
        }
        let mips = file.cells.len() as i32;
        let mip = match piece.kind {
            Kind::Deplete => {
                let (value, max) = match piece.name {
                    "ui\\bm\\stFrc.bm" => (hud.force.clamp(0, 400), 400),
                    "ui\\bm\\stShield.bm" => (hud.shields.clamp(0, 200), 200),
                    _ => (hud.health.clamp(0, hud.max_health.max(1)), hud.max_health.max(1)),
                };
                (mips - 1) * (max - value) / max
            }
            Kind::Fill => hud.battery.clamp(0, 200) * (mips - 1) / 200,
            Kind::Toggle => {
                if hud.field_light {
                    (mips - 1).min(1)
                } else {
                    0
                }
            }
            Kind::Panel => 0,
        }
        .clamp(0, mips - 1) as usize;
        // The force surge replaces the force meter with its own single frame.
        let surge = piece.name == "ui\\bm\\stFrc.bm" && hud.force_surge;
        let cell = if surge { file.cells.first() } else { file.cells.get(mip) };
        let Some(cell) = cell else { continue };
        let (ox, oy) = origin(piece.panel);
        canvas.blit_indexed(
            [ox + file.x_pos * HUD_SCALE, oy + file.y_pos * HUD_SCALE],
            cell.width,
            cell.height,
            &cell.pixels,
            palette,
            HUD_SCALE,
        );
    }

    // Numbers: three digits, as `stdString_snprintf("%03d")` does in the engine.
    let fonts: Vec<Option<sft::Font>> = NUMBERS
        .iter()
        .enumerate()
        .map(|(i, _)| gobs.read(number_font(i, hud)).and_then(|d| sft::parse(&d)))
        .collect();
    let values = [hud.health, hud.shields, hud.ammo];
    for (i, ((_, panel, x, y), font)) in NUMBERS.iter().zip(fonts.iter()).enumerate() {
        let Some(font) = font else { continue };
        let text = if values[i] == -999 {
            ":::".to_string()
        } else {
            format!("{:03}", values[i].clamp(0, 999))
        };
        // The numbers are colormap-indexed, like every other level asset: the digit
        // font's own bytes pick the colour.
        let (ox, oy) = origin(*panel);
        canvas.draw_text_palette(
            font,
            ox + x * HUD_SCALE,
            oy + y * HUD_SCALE,
            &text,
            palette,
            HUD_SCALE,
        );
    }

    if hud.crosshair {
        draw_crosshair(canvas, palette);
    }
    if let Some(marker) = &hud.target {
        draw_target(canvas, palette, marker);
    }
    let defs = gobs
        .read("misc\\items.dat")
        .map(|d| items(&String::from_utf8_lossy(&d)))
        .unwrap_or_default();
    draw_item(canvas, gobs, palette, hud, &defs);
}

/// The aiming reticle: four bars in colormap entry 0x30, from 6 to 18 units out, which is
/// what `jkHud_Draw` fills (it draws rects, not a bitmap).
fn draw_crosshair(canvas: &mut Canvas, palette: &[[u8; 3]; 256]) {
    let [colour] = [palette[0x30]];
    let (cx, cy) = (canvas.width as i32 / 2, canvas.height as i32 / 2);
    let (inner, outer) = (6 * HUD_SCALE, 18 * HUD_SCALE);
    let arm = outer - inner;
    for [x, y, w, h] in [
        [cx - outer, cy - HUD_SCALE / 2, arm, HUD_SCALE],
        [cx + inner, cy - HUD_SCALE / 2, arm, HUD_SCALE],
        [cx - HUD_SCALE / 2, cy - outer, HUD_SCALE, arm],
        [cx - HUD_SCALE / 2, cy + inner, HUD_SCALE, arm],
    ] {
        for row in 0..h {
            for col in 0..w {
                let (px, py) = (x + col, y + row);
                if px < 0 || py < 0 || px >= canvas.width as i32 || py >= canvas.height as i32 {
                    continue;
                }
                let at = ((py as u32 * canvas.width + px as u32) * 4) as usize;
                canvas.rgba[at..at + 4].copy_from_slice(&[colour[0], colour[1], colour[2], 255]);
            }
        }
    }
}

/// The force target's marker: three circles on the target's place. Each is one
/// `rdPrimit2_DrawClippedCircle` (`0x446d10`), which joins a point every 20 degrees from 0 to 360:
/// 18 chords, each end `ftol(cos(a) * r)` and `ftol(sin(a) * r)` from the centre.
fn draw_target(canvas: &mut Canvas, palette: &[[u8; 3]; 256], marker: &TargetMarker) {
    for (radius, colour) in marker.radii.iter().zip(marker.colors) {
        let point = |step: i32| {
            let angle = (step as f32 * 20.0).to_radians();
            [marker.x + (angle.cos() * *radius as f32) as i32, marker.y + (angle.sin() * *radius as f32) as i32]
        };
        for step in 0..18 {
            canvas.line(point(step), point(step + 1), palette, colour);
        }
    }
}

/// The item in hand: the bracketed icon at the bottom of the screen and its count.
fn draw_item(canvas: &mut Canvas, gobs: &gob::GobSet, palette: &[[u8; 3]; 256], hud: &Hud, defs: &[ItemDef]) {
    let Some(item) = hud.item.as_deref() else { return };
    let width = canvas.width as i32;
    let height = canvas.height as i32;
    // The engine's own anchors (`jkHudInv_Setup`): a 24px slot centred on the screen,
    // 36px up from the bottom, with a 184x24 clearing behind it.
    let slot_x = (width - 24 * HUD_SCALE) >> 1;
    let slot_y = height - 36 * HUD_SCALE;
    let Some(brackets) = load(gobs, "ui\\bm\\icbrack8.bm") else { return };
    let Some(cell) = brackets.cells.first() else { return };
    let bracket_x = (width - cell.width as i32 * HUD_SCALE) >> 1;
    let bracket_y = height - ((cell.height as i32 - 24 * HUD_SCALE) >> 1) - 36 * HUD_SCALE;
    // The bracket frame first, then the icon inside it: the frame's interior is opaque
    // black, so drawing the icon after it is what makes the item visible.
    canvas.blit_indexed([bracket_x, bracket_y], cell.width, cell.height, &cell.pixels, palette, HUD_SCALE);
    if let Some(cell) = load(gobs, &icon_for(defs, item))
        .or_else(|| load(gobs, "ui\\bm\\icdefau8.bm"))
        .and_then(|icon| icon.cells.first().cloned())
    {
        let x = slot_x - (cell.width as i32 - 24 * HUD_SCALE) / 2;
        let y = slot_y - (cell.height as i32 - 24 * HUD_SCALE) / 2;
        canvas.blit_indexed([x, y], cell.width, cell.height, &cell.pixels, palette, HUD_SCALE);
    }
    let Some(font) = load_font(gobs, "ui\\sft\\helthnum.sft") else { return };
    // Left of the brackets, right-aligned count then the item name, as `jkHudInv_Draw`
    // lays them out at `field_0 + 14`.
    let text = format!("{}", hud.item_count.max(0));
    let count_x = slot_x + 14 * HUD_SCALE - font.text_width(&text) as i32;
    canvas.draw_text_palette(&font, count_x, slot_y + 2, &text, palette, HUD_SCALE);
}

/// The scroll strip down the right edge: one icon per carried item, 28px apart.
///
/// `selected` lights one entry — the inventory's own cursor — with a box the palette's near-white
/// drawn round it, and `open` marks the strip while the inventory is open. The engine frames the
/// selected item the same way; the box is the port's because the inventory screen's own art is
/// drawn by `jkHudInv` code this tree does not carry.
fn draw_carried(
    canvas: &mut Canvas,
    gobs: &gob::GobSet,
    palette: &[[u8; 3]; 256],
    hud: &Hud,
    selected: Option<usize>,
    open: bool,
) {
    let defs = gobs
        .read("misc\\items.dat")
        .map(|d| items(&String::from_utf8_lossy(&d)))
        .unwrap_or_default();
    let x = canvas.width as i32 - 32 * HUD_SCALE;
    // The brightest palette entry is the box's colour: the palette carries no fixed white, and a
    // hard index would draw black on some `.cmp` ramps.
    let lit = (0..256u16)
        .max_by_key(|&i| {
            let [r, g, b] = palette[i as usize];
            r as u32 + g as u32 + b as u32
        })
        .unwrap_or(0) as u8;
    // `jkHudInv_Draw`'s carried loop needs the type's own inventory art (`type + 0x98 != 0`) and draws
    // nothing for a type without it — unlike the selected item's row, which falls back to a default
    // art. A bin with no icon is therefore *absent* from the strip, not a placeholder, and the strip's
    // step follows the entries that actually drew.
    let mut shown = 0i32;
    for (index, (item, _count)) in hud.carried.iter().enumerate() {
        let Some(cell) = load(gobs, &icon_for(&defs, item)).and_then(|f| f.cells.first().cloned())
        else {
            continue;
        };
        let n = shown;
        shown += 1;
        let y = 8 + n * 28 * HUD_SCALE;
        if open && selected == Some(index) {
            // The box sits one scaled pixel outside the icon, so a highlight never covers the art.
            let (w, h) = (
                cell.width as i32 * HUD_SCALE,
                cell.height as i32 * HUD_SCALE,
            );
            let (l, t) = (x - HUD_SCALE, y - HUD_SCALE);
            for i in l..=l + w {
                canvas.put(i, t, palette, lit);
                canvas.put(i, t + h, palette, lit);
            }
            for j in t..=t + h {
                canvas.put(l, j, palette, lit);
                canvas.put(l + w, j, palette, lit);
            }
        }
        canvas.blit_indexed([x, y], cell.width, cell.height, &cell.pixels, palette, HUD_SCALE);
        // `jkHudInv_Draw`'s carried-list loop copies only the icon (`stdDisplay_VBufferCopy`); the
        // count is drawn beside the *selected* item's row further down, which `draw_item` does.
    }
}

/// An item's icon: the `items.dat` record's own name when the item is known, the
/// name-based rule otherwise.
fn icon_for(defs: &[ItemDef], name: &str) -> String {
    match defs.iter().find(|d| d.name == name) {
        Some(def) => def.icon(8),
        None => format!("ui\\bm\\ic{}{}.bm", name.chars().take(5).collect::<String>(), 8),
    }
}

fn load_font(gobs: &gob::GobSet, name: &str) -> Option<sft::Font> {
    sft::parse(&gobs.read(name)?)
}

fn load(gobs: &gob::GobSet, name: &str) -> Option<bm::Bm> {
    bm::parse(&gobs.read(name)?)
}

#[cfg(test)]
mod carried_tests {
    use super::*;

    /// The status bar's strip: only bins with a count, in the table's own order.
    #[test]
    fn the_carried_list_is_the_bins_that_are_held() {
        let defs = items(
            "bryar_pistol 11 min 0 max 1 flags 0x5\n\
             bactatank 40 min 0 max 5 flags 0x102 cog=item_bacta.cog\n\
             keyred 29 min 0 max 1 flags 0x0\n",
        );
        let mut inv = std::collections::BTreeMap::new();
        inv.insert(40, 2.0);
        inv.insert(29, 1.0);
        inv.insert(11, 0.0);
        // The table's order, not the bins' numeric order: 40 comes before 29 there.
        assert_eq!(
            carried(&inv, &defs),
            vec![("bactatank".to_string(), 2), ("keyred".to_string(), 1)]
        );
        // An empty inventory carries nothing, and a fractional count rounds.
        assert!(carried(&std::collections::BTreeMap::new(), &defs).is_empty());
        inv.insert(11, 0.6);
        let bryar = carried(&inv, &defs)
            .into_iter()
            .find(|(name, _)| name == "bryar_pistol")
            .expect("a held bryar is missing from the strip");
        assert_eq!(bryar.1, 1, "0.6 did not round to 1");
    }
}

#[cfg(test)]
mod items_tests {
    use super::*;

    /// `misc\items.dat`'s own shape: a `cog=<path>` word after the flags column. The parser
    /// used to stop at `max`, which dropped every weapon script without saying so.
    #[test]
    fn the_item_table_keeps_the_cog_column() {
        let text = "# bins\nfists 1 0 1 0x024 cog=weap_fists.cog\nbacta_tank 22 0 5 0x004\n";
        let defs = items(text);
        assert_eq!(defs.len(), 2);
        assert_eq!(defs[0].cog.as_deref(), Some("weap_fists.cog"), "the cog was dropped");
        assert_eq!(defs[0].flags, "0x024");
        assert_eq!(defs[0].max, 1);
        assert_eq!(defs[1].cog, None, "an item with no cog grew one");
    }

    /// The force rows spell `max` as a decimal — `f_jump 21 0 4.0 0x108 cog=force_jump.cog` — and an
    /// integer-only parse dropped all eight powers without saying so: 41 rows in the shipped file name
    /// a cog, only 24 reached the map, and `set_bin(21)` then queued nothing.
    #[test]
    fn the_force_rows_survive_a_decimal_maximum() {
        let text = "f_jump 21 0 4.0 0x108 cog=force_jump.cog\nf_speed 22 0 4.5 0x108\n";
        let defs = items(text);
        assert_eq!(defs.len(), 2, "a decimal `max` dropped the row");
        assert_eq!(defs[0].id, 21);
        assert_eq!(defs[0].max, 4);
        assert_eq!(defs[0].cog.as_deref(), Some("force_jump.cog"));
        assert_eq!(defs[1].max, 5, "4.5 should round to 5");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depletion_and_fill_frames_follow_the_engine() {
        // 6 frames of health at full, half and empty.
        let frames = 6;
        let mip = |value: i32, max: i32| (frames - 1) * (max - value) / max;
        assert_eq!(mip(100, 100), 0);
        assert_eq!(mip(50, 100), 2);
        assert_eq!(mip(0, 100), 5);
        // Battery fills the other way: empty is frame 0.
        let fill = |value: i32| value * (7 - 1) / 200;
        assert_eq!(fill(0), 0);
        assert_eq!(fill(200), 6);
    }

    #[test]
    fn item_icons_follow_the_engines_name_rule() {
        // `sprintf("ui\\bm\\ic%.5s%d.bm", name, bpp)`: the first five characters of the
        // item name, which is why the files are `icbacta8.bm` and `ickeyre8.bm`.
        let bacta = ItemDef { name: "bactatank".into(), id: 34, min: 0, max: 5, flags: String::new(), cog: None };
        assert_eq!(bacta.icon(8), "ui\\bm\\icbacta8.bm");
        let key = ItemDef { name: "keyred".into(), id: 39, min: 0, max: 1, flags: String::new(), cog: None };
        assert_eq!(key.icon(8), "ui\\bm\\ickeyre8.bm");
        let jump = ItemDef { name: "f_jump".into(), id: 20, min: 0, max: 4, flags: String::new(), cog: None };
        assert_eq!(jump.icon(16), "ui\\bm\\icf_jum16.bm");
    }

    /// The force target's marker (`jkHud_Draw` `00407c10:246-273`), each circle one
    /// `rdPrimit2_DrawClippedCircle` (`0x446d10`): in its own palette entry, its chords' ends at
    /// `ftol(cos(a) * r)` and `ftol(sin(a) * r)`, and a radius of 0 a point at the centre.
    #[test]
    fn the_target_marker_draws_each_circle_in_its_own_entry() {
        let mut palette = [[0u8; 3]; 256];
        palette[1] = [255, 0, 0];
        palette[2] = [0, 255, 0];
        let mut canvas = Canvas { width: 100, height: 100, rgba: vec![0; 100 * 100 * 4] };
        draw_target(
            &mut canvas,
            &palette,
            &TargetMarker { x: 50, y: 50, radii: [10, 0, 4], colors: [1, 2, 9] },
        );
        let at = |x: usize, y: usize| -> [u8; 4] {
            canvas.rgba[(y * 100 + x) * 4..(y * 100 + x) * 4 + 4].try_into().unwrap()
        };
        // The first chord leaves (50 + 10, 50); the one from 80 degrees runs through (51, 59).
        assert_eq!(at(60, 50), [255, 0, 0, 255]);
        assert_eq!(at(51, 59), [255, 0, 0, 255]);
        assert_eq!(at(50, 50), [0, 255, 0, 255], "a radius of 0 is the centre alone");
        assert_eq!(at(54, 50), [0, 0, 0, 255], "entry 9 is black, but drawn");
        assert_eq!(at(50, 20), [0, 0, 0, 0], "nothing else is touched");
    }

    #[test]
    fn items_dat_skips_comments_and_keeps_the_maximum() {
        let text = "# header\n\nbactatank  34  0  5  0x020\nenergy 11 0 500 0x080\nbad line\n";
        let items = items(text);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "bactatank");
        assert_eq!(items[0].max, 5);
        assert_eq!(items[1].id, 11);
        assert_eq!(ItemDef::icon(&items[1], 8), "ui\\bm\\icenerg8.bm");
    }

    /// `jkHud_Draw`'s three number fonts: each number's own, until a super word swaps it. Bit 2
    /// (`jkSetSuperFlags(2)`) puts the shield and health numbers in `ArmorNumsSuper.sft`
    /// (`0x407c10:164-168`, `188-192`), and bit 1 the ammo number in `AmoNumsSuper.sft`
    /// (`0x407c10:204-210`). Bit 4 moves no number: it swaps the force meter's frame.
    #[test]
    fn a_super_word_swaps_its_number_font() {
        let mut hud = Hud::default();
        assert_eq!(number_font(0, &hud), "ui\\sft\\helthnum.sft");
        assert_eq!(number_font(1, &hud), "ui\\sft\\armornum.sft");
        assert_eq!(number_font(2, &hud), "ui\\sft\\amonums.sft");
        hud.super_shields = true;
        assert_eq!(number_font(0, &hud), "ui\\sft\\armornumsuper.sft");
        assert_eq!(number_font(1, &hud), "ui\\sft\\armornumsuper.sft");
        assert_eq!(number_font(2, &hud), "ui\\sft\\amonums.sft", "bit 2 leaves the ammo number alone");
        hud.super_ammo = true;
        assert_eq!(number_font(2, &hud), "ui\\sft\\amonumssuper.sft");
        hud.super_shields = false;
        assert_eq!(number_font(0, &hud), "ui\\sft\\helthnum.sft");
        assert_eq!(number_font(2, &hud), "ui\\sft\\amonumssuper.sft", "bit 1 leaves the left panel alone");
    }

    #[test]
    fn defaults_are_in_range() {
        let h = Hud::default();
        assert!(h.health <= h.max_health);
        assert!((0..=200).contains(&h.shields));
        assert!((0..=400).contains(&h.force));
    }
}
