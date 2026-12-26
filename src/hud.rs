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
    /// The item slot's state (`jkHudInv_Draw` `0x4094a0:76-140`): what change it last answered,
    /// when it hides, and its bracket's frame. [`ItemSlot::update`] steps it.
    pub slot: ItemSlot,
    /// What the item slot draws this frame; `None` hides it, as it is hidden until the player's
    /// item or power walk changes the current one.
    pub slot_draw: Option<SlotDraw>,
    /// The bins the strip down the right edge lists, in its order ([`carried`]).
    pub carried: Vec<i32>,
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
            slot: ItemSlot::default(),
            slot_draw: None,
            carried: Vec::new(),
        }
    }
}

/// The item slot's class for an item change, `DAT_00553f60 = 2`: the neighbours are the types whose
/// `items.dat` word carries the item bit (`0x2`: `bactatank`, `irgoggles`, the keys; the weapons
/// are `0x0a4` and never enter the slot).
pub const ITEM_CLASS: i32 = 2;
/// The class for a power change, `DAT_00553f60 = 8`: the force bit.
pub const POWER_CLASS: i32 = 8;
/// `DAT_00553f08 = now + 5000`: how long a change shows the slot.
pub const SLOT_SHOW_MS: u64 = 5000;
/// `DAT_00553f04 = now + 100`: how long a bracket frame holds.
pub const SLOT_FRAME_MS: u64 = 100;

/// The item slot's state, `jkHudInv_Draw` (`0x4094a0:76-140`): the change it last answered, the
/// millisecond it hides at, and its bracket's frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemSlot {
    /// `DAT_00553f90`: the change was the current item's.
    pub item_change: bool,
    /// `DAT_00553f94`: the change was the current power's.
    pub power_change: bool,
    /// `DAT_00553f08`: the millisecond the slot hides at.
    pub hide_at_ms: u64,
    /// `DAT_00553f64`: the class last drawn, [`ITEM_CLASS`] or [`POWER_CLASS`].
    pub last_class: i32,
    /// `DAT_00553f00`: the bracket's frame; `DAT_00553f04` the millisecond it next advances.
    pub frame: usize,
    pub frame_at_ms: u64,
}

impl Default for ItemSlot {
    fn default() -> Self {
        Self {
            item_change: false,
            power_change: false,
            hide_at_ms: 0,
            last_class: 0,
            frame: 0,
            frame_at_ms: 0,
        }
    }
}

/// What the item slot asks of the inventory: the type words and counts of `items.dat`, the two
/// type walks of `sithInventory`, and the two change words the player's controls set.
pub trait SlotBins {
    /// The type's flag word: `2` an item, `8` a power.
    fn type_flags(&self, bin: i32) -> u32;
    /// `__ftol` of the bin's value.
    fn count(&self, bin: i32) -> i32;
    /// `sithInventory_FindPreviousTypeID` (`0x4d1220`): the nearest type below `from`, wrapping
    /// from 199, whose word carries `mask` and `1` and that is available; -1 when there is none.
    fn find_previous_type_id(&self, from: i32, mask: u32) -> i32;
    /// `sithInventory_FindNextTypeID` (`0x4d1180`): the same walk upwards.
    fn find_next_type_id(&self, from: i32, mask: u32) -> i32;
    /// `DAT_008339f0`: the item walk (control `0x19`/`0x1a`) changed the current item.
    fn item_changed(&mut self) -> &mut bool;
    /// `DAT_008339f4`: the power walk changed the current power.
    fn power_changed(&mut self) -> &mut bool;
}

/// One icon of the slot: the bin, its offset from the slot in engine pixels (the current one at 0,
/// the neighbours at `0x20`, `0x40` and `0x60` either side), its type word, and its count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotEntry {
    pub bin: i32,
    pub x_offset: i32,
    pub flags: u32,
    pub count: i32,
}

/// What the item slot draws in one frame: its class, the bracket's frame, and the bins in the
/// order `jkHudInv_Draw` copies them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotDraw {
    pub class: i32,
    pub bracket_frame: usize,
    pub entries: Vec<SlotEntry>,
}

impl ItemSlot {
    /// One frame of the slot (`0x4094a0:76-265`). The change words are read and cleared as the
    /// engine clears them, a change shows the slot for [`SLOT_SHOW_MS`], the class is the item's
    /// unless the change was the power's or there is no current item, the bracket's frame steps
    /// once per frame after [`SLOT_FRAME_MS`] (`bracket_cells` is that bracket's cell count), and
    /// the bin is listed with its neighbours of the class until the walks meet. A bin without a
    /// round ends the list and the show. `None` hides the slot.
    pub fn update(
        &mut self,
        now_ms: u64,
        cur_item: i32,
        cur_power: i32,
        bracket_cells: &dyn Fn(i32) -> usize,
        bins: &mut impl SlotBins,
    ) -> Option<SlotDraw> {
        if !*bins.item_changed() {
            if *bins.power_changed() {
                self.hide_at_ms = now_ms + SLOT_SHOW_MS;
                *bins.power_changed() = false;
                self.power_change = true;
                self.item_change = false;
            }
        } else {
            self.hide_at_ms = now_ms + SLOT_SHOW_MS;
            *bins.item_changed() = false;
            self.item_change = true;
            self.power_change = false;
        }
        if self.hide_at_ms < now_ms {
            self.item_change = false;
            self.power_change = false;
            return None;
        }
        let class = if !self.item_change || cur_item == 0 {
            if !self.power_change || cur_power == 0 {
                return None;
            }
            POWER_CLASS
        } else {
            ITEM_CLASS
        };
        if class != self.last_class {
            self.frame_at_ms = now_ms + SLOT_FRAME_MS;
            self.frame = 0;
            self.last_class = class;
        }
        let cells = bracket_cells(class);
        if 1 < cells && self.frame_at_ms < now_ms {
            self.frame = (self.frame + 1) % cells;
            self.frame_at_ms = now_ms + SLOT_FRAME_MS;
        }
        let bin = if class == POWER_CLASS { cur_power } else { cur_item };
        let mut draw = SlotDraw { class, bracket_frame: self.frame, entries: Vec::new() };
        // The current bin, then the walk back on the left and the walk on on the right, each a
        // further `0x20` out, until the two walks reach each other or the current bin.
        if !self.list(&mut draw, bins, bin, 0) {
            return Some(draw);
        }
        let (mut prev, mut next, mut offset) = (bin, bin, 0x20);
        loop {
            if prev >= 0 {
                prev = bins.find_previous_type_id(prev, class as u32);
            }
            if prev == bin {
                break;
            }
            if prev >= 0 && !self.list(&mut draw, bins, prev, -offset) {
                return Some(draw);
            }
            if next >= 0 {
                next = bins.find_next_type_id(next, class as u32);
            }
            if prev == next {
                return Some(draw);
            }
            if next >= 0 && !self.list(&mut draw, bins, next, offset) {
                return Some(draw);
            }
            offset += 0x20;
            if offset > 0x5f {
                return Some(draw);
            }
        }
        Some(draw)
    }

    /// `0x4094a0:141-148` for one bin: a count under one ends the show; otherwise the bin joins
    /// the list.
    fn list(&mut self, draw: &mut SlotDraw, bins: &impl SlotBins, bin: i32, x_offset: i32) -> bool {
        let count = bins.count(bin);
        if count < 1 {
            self.item_change = false;
            self.power_change = false;
            return false;
        }
        draw.entries.push(SlotEntry { bin, x_offset, flags: bins.type_flags(bin), count });
        true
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

/// The strip down the right of the status bar (`jkHudInv_Draw` `0x4094a0:27-66`): the bins it
/// lists, in its order. First the activated force powers in `misc\items.dat`'s own order, the list
/// `jkHudInv_InitItems` (`0x409c10:19-44`) collects from the word's `0x8` into `DAT_00553f9c`;
/// then the activated items (the word's `0x2`: the keys, the goggles, the field light; never a
/// weapon, `0x0a4`) by bin number. "Activated" is `sithInventory_IsInventoryActivated` (`0x4d2110`):
/// a registered bin whose activated bit is set, by `SetInvActivated` or `ActivateBin`. A count is
/// no part of it, and neither is a bin the player merely holds. The draw skips a type without its
/// own icon, as the engine tests `type + 0x98` there.
pub fn carried(defs: &[ItemDef], word: impl Fn(i32) -> u32, activated: impl Fn(i32) -> bool) -> Vec<i32> {
    defs.iter()
        .filter(|def| word(def.id) & 0x8 != 0 && activated(def.id))
        .map(|def| def.id)
        .chain((0..200).filter(|bin| word(*bin) & 0x2 != 0 && activated(*bin)))
        .collect()
}

/// How many icons the strip holds (`jkHudInv_LoadItemRes` `0x409cb0:167-168`:
/// `DAT_00553f6c = (height - 0x4c) / 0x1c`), on a canvas of `height` pixels at `scale`.
fn strip_cap(height: i32, scale: i32) -> usize {
    ((height - 0x4c * scale) / (0x1c * scale)).max(0) as usize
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
        (0 | 1, true, _) => SUPER_SHIELDS_FONT,
        (2, _, true) => SUPER_AMMO_FONT,
        _ => NUMBERS[index].0,
    }
}

const SUPER_SHIELDS_FONT: &str = "ui\\sft\\armornumsuper.sft";
const SUPER_AMMO_FONT: &str = "ui\\sft\\amonumssuper.sft";

/// The HUD's art and fonts, read from the install once: `jkHud_Open` (`0x407560`) loads the status
/// bar's bitmaps and its number fonts when the HUD opens, and `jkHudInv_LoadItemRes` (`0x409cb0`)
/// the item art and `misc\items.dat` once a level. None of it changes while the game runs, so the
/// draws read this and not the GOB. The 8-bit pair, for the port's indexed canvas.
pub struct Art {
    /// [`PIECES`], in its order; a bitmap the install lacks is `None`, and its draw is skipped.
    pieces: Vec<Option<bm::Bm>>,
    /// The slot's brackets: `icbrack8.bm` for an item, `forcebrack8.bm` for a power.
    brackets: [Option<bm::Bm>; 2],
    /// `IcDefau8.bm`, the icon of a type with none of its own.
    default_icon: Option<bm::Bm>,
    /// The number fonts by name: [`NUMBERS`]' three, then the two a super word swaps in.
    number_fonts: Vec<(&'static str, Option<sft::Font>)>,
    /// `helthnum.sft`, which draws an item's count.
    count_font: Option<sft::Font>,
    /// `misc\items.dat`.
    defs: Vec<ItemDef>,
    /// Each definition's own icon, `ui\bm\ic%.5s8.bm`.
    icons: Vec<Option<bm::Bm>>,
}

impl Art {
    pub fn load(gobs: &gob::GobSet) -> Art {
        let defs = gobs
            .read("misc\\items.dat")
            .map(|d| items(&String::from_utf8_lossy(&d)))
            .unwrap_or_default();
        let number_fonts = NUMBERS
            .iter()
            .map(|(name, _, _, _)| (*name, load_font(gobs, name)))
            .chain([(SUPER_SHIELDS_FONT, load_font(gobs, SUPER_SHIELDS_FONT)), (SUPER_AMMO_FONT, load_font(gobs, SUPER_AMMO_FONT))])
            .collect();
        Art {
            pieces: PIECES.iter().map(|piece| load(gobs, piece.name)).collect(),
            brackets: [load(gobs, bracket_name(ITEM_CLASS)), load(gobs, bracket_name(POWER_CLASS))],
            default_icon: load(gobs, "ui\\bm\\icdefau8.bm"),
            number_fonts,
            count_font: load_font(gobs, "ui\\sft\\helthnum.sft"),
            icons: defs.iter().map(|def| load(gobs, &def.icon(8))).collect(),
            defs,
        }
    }

    /// The bracket's cell count, which `jkHudInv_Draw` reads at `bitmap + 0x64` to step its frame.
    pub fn bracket_cells(&self, class: i32) -> usize {
        self.brackets[usize::from(class == POWER_CLASS)].as_ref().map_or(0, |bm| bm.cells.len())
    }

    /// The font one of the three numbers draws in: [`number_font`]'s choice, loaded.
    fn number_font(&self, index: usize, hud: &Hud) -> Option<&sft::Font> {
        let name = number_font(index, hud);
        self.number_fonts.iter().find(|(n, _)| *n == name).and_then(|(_, font)| font.as_ref())
    }

    /// A bin's icon: its type's own for the types `jkHudInv_LoadItemRes` loads one for (word `0x2`
    /// or `0x8`; a weapon has none), else the default's first cell.
    fn icon(&self, bin: i32, flags: u32) -> Option<&bm::Cell> {
        let own = (flags & 0xa != 0)
            .then(|| self.defs.iter().position(|def| def.id == bin))
            .flatten()
            .and_then(|at| self.icons.get(at))
            .and_then(Option::as_ref)
            .or(self.default_icon.as_ref())?;
        own.cells.first()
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
pub fn draw(canvas: &mut Canvas, art: &Art, palette: &[[u8; 3]; 256], hud: &Hud) {
    draw_selected(canvas, art, palette, hud, None, false);
}

/// The status bar, with the carried strip's selection lit: `selected` indexes `hud.carried`,
/// and `open` is the inventory's own mode (a frame round the strip, as the inventory screen does).
///
/// Separate from `draw` so the selection can be checked without a screen: the canvas is pixels,
/// and a gate can count them.
pub fn draw_selected(
    canvas: &mut Canvas,
    art: &Art,
    palette: &[[u8; 3]; 256],
    hud: &Hud,
    selected: Option<usize>,
    open: bool,
) {
    // The scroll strip runs down the right edge underneath the status panel, so it is
    // drawn first.
    draw_carried(canvas, art, palette, hud, selected, open);
    let (mut left_y, mut right_x, mut right_y) = (0, 0, 0);
    // Panels first: the meters are positioned relative to them.
    for (piece, file) in PIECES.iter().zip(&art.pieces).filter(|(p, _)| matches!(p.kind, Kind::Panel)) {
        let Some(file) = file else { continue };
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

    for (piece, file) in PIECES.iter().zip(&art.pieces).filter(|(p, _)| !matches!(p.kind, Kind::Panel)) {
        let Some(file) = file else { continue };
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
    let values = [hud.health, hud.shields, hud.ammo];
    for (i, (_, panel, x, y)) in NUMBERS.iter().enumerate() {
        let Some(font) = art.number_font(i, hud) else { continue };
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
    draw_item(canvas, art, palette, hud.slot_draw.as_ref());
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

/// The slot's bracket bitmap: `DAT_00553f80` (`icBrack8.bm`) for an item, `DAT_00553f84`
/// (`forceBrack8.bm`) for a power (`jkHudInv_LoadItemRes` `0x409cb0:49-60`).
fn bracket_name(class: i32) -> &'static str {
    if class == POWER_CLASS { "ui\\bm\\forcebrack8.bm" } else { "ui\\bm\\icbrack8.bm" }
}


/// The count an item's icon draws (`0x4094a0:149-166`, for the types with bit `0x2`): `None` under
/// two rounds; otherwise the first three characters of `%d`, at `0x12` for one digit and at `0xe`
/// from two.
fn count_text(count: i32) -> Option<(String, i32)> {
    let text: String = format!("{count}").chars().take(3).collect();
    match count.min(99) {
        i32::MIN..=1 => None,
        2..=9 => Some((text, 0x12)),
        _ => Some((text, 0xe)),
    }
}

/// The item slot, `jkHudInv_Draw` (`0x4094a0:134-265`): the bracket of the class with its frame,
/// then each listed bin's icon and, for an item, its count.
fn draw_item(canvas: &mut Canvas, art: &Art, palette: &[[u8; 3]; 256], draw: Option<&SlotDraw>) {
    let Some(draw) = draw else { return };
    let width = canvas.width as i32;
    let height = canvas.height as i32;
    let scale = HUD_SCALE;
    // `jkHudInv_LoadItemRes` `0x409cb0:146-147`: a 24px box centred on the screen, 36px up from
    // the bottom.
    let slot_x = (width - 24 * scale) >> 1;
    let slot_y = height - 36 * scale;
    if let Some(cell) = art.brackets[usize::from(draw.class == POWER_CLASS)]
        .as_ref()
        .and_then(|bm| bm.cells.get(draw.bracket_frame))
    {
        // `:150-151`: the bracket centred on the box. Its interior is opaque black, so the icons
        // go over it.
        let x = (width - cell.width as i32 * scale) >> 1;
        let y = height - ((cell.height as i32 - 24) >> 1) * scale - 36 * scale;
        canvas.blit_indexed([x, y], cell.width, cell.height, &cell.pixels, palette, scale);
    }
    let font = art.count_font.as_ref();
    for entry in &draw.entries {
        let x = slot_x + entry.x_offset * scale;
        // `:137-148`: the type's icon, `ui\bm\ic%.5s8.bm` for the types `jkHudInv_LoadItemRes`
        // loads one for (word `0x2` or `0x8`: the items and the powers; a weapon has none and
        // takes the default), else `IcDefau8.bm`; frame 0 at the box's corner.
        if let Some(cell) = art.icon(entry.bin, entry.flags) {
            canvas.blit_indexed([x, slot_y], cell.width, cell.height, &cell.pixels, palette, scale);
        }
        if entry.flags & 2 != 0
            && let Some((text, dx)) = count_text(entry.count)
            && let Some(font) = font.as_ref()
        {
            canvas.draw_text_palette(font, x + dx * scale, slot_y + 2 * scale, &text, palette, scale);
        }
    }
}

/// The scroll strip down the right edge: one icon per carried item, 28px apart.
///
/// `selected` lights one entry — the inventory's own cursor — with a box the palette's near-white
/// drawn round it, and `open` marks the strip while the inventory is open. The engine frames the
/// selected item the same way; the box is the port's because the inventory screen's own art is
/// drawn by `jkHudInv` code this tree does not carry.
fn draw_carried(canvas: &mut Canvas, art: &Art, palette: &[[u8; 3]; 256], hud: &Hud, selected: Option<usize>, open: bool) {
    // `jkHudInv_LoadItemRes` `0x409cb0:167-168`: the icons hang `0x20` in from the right edge.
    let x = canvas.width as i32 - 0x20 * HUD_SCALE;
    let cap = strip_cap(canvas.height as i32, HUD_SCALE);
    // The brightest palette entry is the box's colour: the palette carries no fixed white, and a
    // hard index would draw black on some `.cmp` ramps.
    let lit = (0..256u16)
        .max_by_key(|&i| {
            let [r, g, b] = palette[i as usize];
            r as u32 + g as u32 + b as u32
        })
        .unwrap_or(0) as u8;
    // `jkHudInv_Draw` `0x4094a0:36-66`: each listed bin draws only while its type has its own art
    // (`type + 0x98 != 0`); a type without it is skipped without a step, and the loop stops at the
    // cap.
    let mut shown = 0i32;
    for (index, bin) in hud.carried.iter().enumerate() {
        if shown as usize >= cap {
            break;
        }
        let Some(cell) = art
            .defs
            .iter()
            .position(|def| def.id == *bin)
            .and_then(|at| art.icons.get(at))
            .and_then(Option::as_ref)
            .and_then(|bm| bm.cells.first())
        else {
            continue;
        };
        let n = shown;
        shown += 1;
        // `0x4094a0:31-32`: the first icon `8` down, the rest `0x1c` apart.
        let y = (8 + n * 0x1c) * HUD_SCALE;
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

fn load_font(gobs: &gob::GobSet, name: &str) -> Option<sft::Font> {
    sft::parse(&gobs.read(name)?)
}

fn load(gobs: &gob::GobSet, name: &str) -> Option<bm::Bm> {
    bm::parse(&gobs.read(name)?)
}

#[cfg(test)]
mod carried_tests {
    use super::*;

    /// The status bar's strip (`jkHudInv_Draw` `0x4094a0:27-66`): the activated powers in the
    /// table's own order, then the activated items by bin; a held but not activated bin is not in
    /// it, and neither is a weapon.
    #[test]
    fn the_strip_lists_the_activated_powers_then_the_items() {
        // Rows as the shipped table spells them: name, bin, min, max, word, then `cog=`.
        let defs = items(
            "f_speed 22 0 4.0 0x108 cog=force_speed.cog\n\
             f_jump 21 0 4.0 0x108 cog=force_jump.cog\n\
             bactatank 40 0 5 0x102 cog=item_bacta.cog\n\
             keyred 46 0 1 0x042 cog=item_keyred.cog\n\
             irgoggles 41 0 1 0x102 cog=item_irgoggles.cog\n\
             bryar_pistol 2 0 1 0x0a4 cog=weap_bryar.cog\n",
        );
        let word = |bin: i32| {
            defs.iter()
                .find(|def| def.id == bin)
                .and_then(|def| u32::from_str_radix(def.flags.trim_start_matches("0x"), 16).ok())
                .unwrap_or(0)
        };
        // The table's order, not the bins': jump (21) is listed after speed (22) because the
        // file lists it after.
        let activated = |bin: i32| [22, 21, 46].contains(&bin);
        assert_eq!(carried(&defs, word, activated), [22, 21, 46]);
        // A bacta tank the player holds is not activated: it is the item walk's, not the strip's.
        assert!(word(40) & 0x2 != 0 && !activated(40));
        // With every bin activated the items follow by bin number, and a weapon's word has no item
        // bit: an activated bryar never joins.
        let all = |_: i32| true;
        assert_eq!(carried(&defs, word, all), [22, 21, 40, 41, 46]);
        assert!(carried(&defs, word, |_: i32| false).is_empty());
    }

    /// `DAT_00553f6c = (height - 0x4c) / 0x1c`: fourteen icons on the engine's 480 lines, and the
    /// same share of a canvas drawn at the status bar's scale.
    #[test]
    fn the_strip_holds_one_icon_per_28_lines() {
        assert_eq!(strip_cap(480, 1), 14);
        assert_eq!(strip_cap(480, 2), 5);
        assert_eq!(strip_cap(600, 2), 8);
        assert_eq!(strip_cap(240, 2), 1);
        assert_eq!(strip_cap(48, 2), 0);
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

#[cfg(test)]
mod slot_tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    /// An inventory whose types are the slot's three reads: the word, the count, and whether the
    /// bin is available to the two walks. The words are the shipped table's (`bactatank` `0x102`
    /// with bit 0, which `sithInventory_RegisterType` adds to every registered type and both
    /// walks require).
    #[derive(Default)]
    struct FakeBins {
        types: BTreeMap<i32, (u32, i32)>,
        available: BTreeSet<i32>,
        item_changed: bool,
        power_changed: bool,
    }

    impl FakeBins {
        fn add(&mut self, bin: i32, word: u32, count: i32) {
            self.types.insert(bin, (word, count));
            self.available.insert(bin);
        }

        fn fits(&self, bin: i32, mask: u32) -> bool {
            self.types.get(&bin).is_some_and(|(word, _)| word & mask != 0 && word & 1 != 0)
                && self.available.contains(&bin)
        }
    }

    impl SlotBins for FakeBins {
        fn type_flags(&self, bin: i32) -> u32 {
            self.types.get(&bin).map_or(0, |t| t.0)
        }

        fn count(&self, bin: i32) -> i32 {
            self.types.get(&bin).map_or(0, |t| t.1)
        }

        fn find_previous_type_id(&self, from: i32, mask: u32) -> i32 {
            (0..from.max(0)).rev().chain(((from + 1)..200).rev()).find(|bin| self.fits(*bin, mask)).unwrap_or(-1)
        }

        fn find_next_type_id(&self, from: i32, mask: u32) -> i32 {
            ((from + 1)..200).chain(0..from.max(0)).find(|bin| self.fits(*bin, mask)).unwrap_or(-1)
        }

        fn item_changed(&mut self) -> &mut bool {
            &mut self.item_changed
        }

        fn power_changed(&mut self) -> &mut bool {
            &mut self.power_changed
        }
    }

    fn entries(draw: &SlotDraw) -> Vec<(i32, i32)> {
        draw.entries.iter().map(|entry| (entry.bin, entry.x_offset)).collect()
    }

    /// `jkHudInv_Draw` `0x4094a0:76-133`: hidden until the item walk changes the current item,
    /// shown for 5000 ms in the item class, the current bin between the walk back and the walk on,
    /// each `0x20` further out until they meet at the current bin (`:170-265`).
    #[test]
    fn the_item_slot_shows_for_five_seconds_after_an_item_change() {
        let mut slot = ItemSlot::default();
        let mut bins = FakeBins::default();
        for (bin, count) in [(2, 50), (3, 120), (7, 5)] {
            bins.add(bin, 0x103, count);
        }
        let one = |_: i32| 1;
        assert_eq!(slot.update(500, 3, 0, &one, &mut bins), None, "hidden with no change");

        bins.item_changed = true;
        let draw = slot.update(1000, 3, 0, &one, &mut bins).expect("shown after the walk");
        assert_eq!(draw.class, ITEM_CLASS);
        assert_eq!(draw.bracket_frame, 0);
        assert_eq!(entries(&draw), [(3, 0), (2, -0x20), (7, 0x20), (7, -0x40), (2, 0x40)]);
        assert!(!bins.item_changed, "the item's word is cleared as it is read");
        slot.update(6000, 3, 0, &one, &mut bins).expect("shown at hide_at");
        assert_eq!(slot.update(6001, 3, 0, &one, &mut bins), None, "hidden past hide_at");
        assert!(!slot.item_change && !slot.power_change);
    }

    /// Both words in one frame (`:76-93`): the item's is read first and the power's waits for the
    /// next frame; read then, a change to no current power shows nothing (`:115-121`), and the
    /// show it started still runs its 5000 ms.
    #[test]
    fn the_power_word_waits_a_frame_and_no_power_shows_nothing() {
        let mut slot = ItemSlot::default();
        let mut bins = FakeBins::default();
        bins.add(3, 0x103, 9);
        let one = |_: i32| 1;
        bins.item_changed = true;
        bins.power_changed = true;
        assert!(slot.update(1000, 3, 0, &one, &mut bins).is_some(), "the item's change shows the slot");
        assert!(!bins.item_changed && bins.power_changed, "the power's word waits for the next frame");
        assert_eq!(slot.update(1016, 3, 0, &one, &mut bins), None, "no current power");
        assert!(!bins.power_changed);
        assert!(slot.power_change && !slot.item_change);
        assert_eq!(slot.hide_at_ms, 1016 + SLOT_SHOW_MS);
        assert_eq!(slot.update(1016 + SLOT_SHOW_MS, 3, 0, &one, &mut bins), None);
        assert!(slot.power_change, "the word is only cleared by the hide");
        assert_eq!(slot.update(1017 + SLOT_SHOW_MS, 3, 0, &one, &mut bins), None);
        assert!(!slot.power_change);
    }

    /// The power walk's change shows the power class, whose four-frame bracket steps once per
    /// draw once 100 ms have passed, however late the draw is (`:128-133`); with one power the
    /// two walks both answer -1 and meet at once.
    #[test]
    fn the_power_change_shows_the_power_class_and_steps_its_bracket() {
        let mut slot = ItemSlot::default();
        let mut bins = FakeBins::default();
        bins.add(22, 0x109, 1);
        let four = |_: i32| 4;
        bins.power_changed = true;
        let draw = slot.update(10_000, 0, 22, &four, &mut bins).expect("shown");
        assert_eq!((draw.class, draw.bracket_frame), (POWER_CLASS, 0));
        assert_eq!(entries(&draw), [(22, 0)]);
        assert_eq!(slot.frame_at_ms, 10_100);
        assert_eq!(slot.update(10_100, 0, 22, &four, &mut bins).unwrap().bracket_frame, 0, "not at frame_at");
        assert_eq!(slot.update(10_101, 0, 22, &four, &mut bins).unwrap().bracket_frame, 1);
        assert_eq!(slot.update(10_500, 0, 22, &four, &mut bins).unwrap().bracket_frame, 2, "one step per draw");
        assert_eq!(slot.frame_at_ms, 10_600);
        assert_eq!(slot.update(10_601, 0, 22, &four, &mut bins).unwrap().bracket_frame, 3);
        assert_eq!(slot.update(10_701, 0, 22, &four, &mut bins).unwrap().bracket_frame, 3, "not at frame_at");
        assert_eq!(slot.update(10_702, 0, 22, &four, &mut bins).unwrap().bracket_frame, 0, "round four frames");
        assert_eq!(slot.update(15_000, 0, 22, &four, &mut bins).is_some(), true, "shown at hide_at");
        assert_eq!(slot.update(15_001, 0, 22, &four, &mut bins), None, "hidden 5000 ms after the change");
        // A change back to the item class starts the bracket at its first frame again.
        bins.add(3, 0x103, 9);
        bins.item_changed = true;
        let draw = slot.update(20_000, 3, 22, &four, &mut bins).expect("shown");
        assert_eq!((draw.class, draw.bracket_frame), (ITEM_CLASS, 0));
        assert_eq!(entries(&draw), [(3, 0)]);
    }

    /// A bin without a round ends the show and the list, from the current bin or from a
    /// neighbour (`:141-148`, `184-189`).
    #[test]
    fn a_bin_without_rounds_ends_the_show() {
        let mut slot = ItemSlot::default();
        let mut bins = FakeBins::default();
        for (bin, count) in [(2, 50), (3, 0), (7, 5)] {
            bins.add(bin, 0x103, count);
        }
        let one = |_: i32| 1;
        bins.item_changed = true;
        let draw = slot.update(0, 3, 0, &one, &mut bins).expect("the bracket still draws");
        assert!(draw.entries.is_empty(), "the current bin has no round: no icon");
        assert!(!slot.item_change && !slot.power_change);
        assert_eq!(slot.update(1, 3, 0, &one, &mut bins), None);

        bins.types.get_mut(&2).unwrap().1 = 0;
        bins.types.get_mut(&3).unwrap().1 = 9;
        bins.item_changed = true;
        let draw = slot.update(2, 3, 0, &one, &mut bins).expect("the bracket still draws");
        assert_eq!(entries(&draw), [(3, 0)], "the walk back meets the empty bin and stops");
        assert!(!slot.item_change);
        assert_eq!(slot.update(3, 3, 0, &one, &mut bins), None);
    }

    /// `0x4094a0:149-166`: an item's count from two rounds, `%d` cut to three characters, one
    /// digit at `x + 0x12` and more at `x + 0xe`.
    #[test]
    fn an_item_count_starts_at_two_rounds() {
        assert_eq!(count_text(1), None);
        assert_eq!(count_text(0), None);
        assert_eq!(count_text(2), Some(("2".to_string(), 0x12)));
        assert_eq!(count_text(9), Some(("9".to_string(), 0x12)));
        assert_eq!(count_text(10), Some(("10".to_string(), 0xe)));
        assert_eq!(count_text(100), Some(("100".to_string(), 0xe)));
        assert_eq!(count_text(1234), Some(("123".to_string(), 0xe)), "cut to three characters");
    }
}
