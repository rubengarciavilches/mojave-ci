//! The barter menu's unit (the Xbox PDB's barter menu source; the translation
//! is engine-fallout-interface's `bartermenu.rs`, which these functions replace at the same
//! addresses): the `ListBox<ItemChange *>` instance's methods the unit holds (its constructor and
//! destructor, `RemoveAll`, `Sort`, `Filter`, `IsEnabled`, `Highlight`, `RestoreListState`, the
//! callback walk, `GetHighlightTarget`, the deleting destructor and the last tile) and `BarterMenu`
//! itself (its life, `Create`, `DoClick`, `DoEnter`, `DoLeave`, the two first-pass filters,
//! `RemoveStolenItems`, `GetSortValue`, `SortFunc`, `GetTransactItem`, `InitFunc`, `DoGamepad`,
//! `DoWheelMove`, `ItemSelectCallback`, the transaction-list edits, `CompleteTransaction`,
//! `SetFilterModeTitle`, `FilterModeFunc`, the refresh request and `DoIdle`).
//!
//! **Native.** The exe's order of work. Calls to functions no family types stay calls by address
//! (the list's constructor, sort and destructor, the base construction and registration, the
//! frees, a node's and an item's deletes, the trait ids by name, the tile's getters and setters,
//! the roundings, the strings, the menu's and the interface manager's functions, the audio, the
//! settings, the inventory and the barter formulas). The family's own functions are called
//! through `typed_call!`, `007304b0` by address. What the exe calls
//! that is a plain read or store is done in place: a list node's item and next (`006815c0`,
//! `00726070`), the words at +0/+4/+8/+0xc of an object (`00559450`, `00726070`, `0044ddc0`,
//! `0084e3a0`), the player's process (`008d8520`) and a list's emptiness (`008256d0`); the
//! interface unit's, the item list box's and this family's other in-place lists cover them in the
//! differential tests.
//!
//! **Floats.** The menus run on the main thread ([`Threads::Main`]) at plain `f32` precision. The
//! steps the exe computes in x87 (a value times a multiplier, a discount's share of a hundred, the
//! transaction amount's sum, a page step's division) keep the exact helpers of `engine_core::x87`,
//! each result stored to a `float` where the exe stores one; `_ftol2` stays the C runtime family's
//! call.

use super::interface_cpp::in_place;
use super::interface_cpp_p2::form_type;
use super::menu_manager_p2::{first_node, fn_007242c0, fn_007242f0, set_flag, static_trait};
use crate::dispatch;
use crate::image;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{
    x87_add, x87_div, x87_fistp64_chop, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    x87_sub, X87Ext,
};

image! {
    /// `ListBox<ItemChange *>` (Xbox PDB), 0x30 bytes: the embedded `BSSimpleList` (`+4` the first
    /// node's item, `+8` the next node), the tile fields and the flags.
    pub struct ListBox / ListBoxImage: 0x30 {
        0x00 vtable: u32,
        0x04 firstItem: u32,
        0x08 secondNode: u32,
        /// `pContainerRect` (Xbox PDB): the tile the items are laid out in.
        0x0c pContainerRect: u32,
        /// `pHighlightedItem` (Xbox PDB).
        0x10 pHighlightedItem: u32,
        /// `pScrollBar` (Xbox PDB).
        0x14 pScrollBar: u32,
        /// `pTemplateName` (Xbox PDB): `const char *`.
        0x18 pTemplateName: u32,
        /// `usNextIndex` (Xbox PDB).
        0x1c usNextIndex: u16,
        0x1e padding_1e: u16,
        /// `fTotalListHeight` (Xbox PDB).
        0x20 fTotalListHeight: f32,
        /// `fSavedHighlightIndex` (Xbox PDB).
        0x24 fSavedHighlightIndex: f32,
        /// `fSavedScrollbarValue` (Xbox PDB).
        0x28 fSavedScrollbarValue: f32,
        /// `usFlags` (Xbox PDB).
        0x2c usFlags: u16,
        0x2e padding_2e: u16,
    }

    /// `BarterMenu` (Xbox PDB), 0x120 bytes; the PC code uses the same field offsets (the
    /// constructor `0072ceb0` writes them).
    pub struct BarterMenu / BarterMenuImage: 0x120 {
        0x00 vtable: u32,
        /// The menu's tile (`Menu`'s).
        0x04 menuTile: u32,
        0x08 padding_08: [u32; 8],
        /// `pTiles` (Xbox PDB): the 0x16 tiles.
        0x28 pTiles: [u32; 0x16],
        /// `pVendorRef` (Xbox PDB): `TESObjectREFR *`.
        0x80 pVendorRef: u32,
        /// `fTransactionAmount` (Xbox PDB).
        0x84 fTransactionAmount: f32,
        /// `iDiscount` (Xbox PDB).
        0x88 iDiscount: i32,
        /// `iPlayerCaps` (Xbox PDB).
        0x8c iPlayerCaps: i32,
        /// `iVendorCaps` (Xbox PDB).
        0x90 iVendorCaps: i32,
        /// `fBuyMult` (Xbox PDB).
        0x94 fBuyMult: f32,
        /// `fSellMult` (Xbox PDB).
        0x98 fSellMult: f32,
        /// `ePlayerFilterMode` (Xbox PDB): 0 to 5.
        0x9c ePlayerFilterMode: i32,
        /// `eVendorFilterMode` (Xbox PDB): 0 to 5.
        0xa0 eVendorFilterMode: i32,
        /// `eFilterSound` (Xbox PDB): a `MENU_SOUNDS` value.
        0xa4 eFilterSound: i32,
        /// `lbPlayerItems` (Xbox PDB).
        0xa8 lbPlayerItems: ListBox = [u8; 0x30],
        /// `lbVendorItems` (Xbox PDB).
        0xd8 lbVendorItems: ListBox = [u8; 0x30],
        /// `plbCurrListbox` (Xbox PDB): the player's (+0xa8) or the vendor's (+0xd8) list.
        0x108 plbCurrListbox: u32,
        /// `ItemsToBuy` (Xbox PDB): a `BSSimpleList<ItemChange *>`.
        0x10c itemsToBuy: u32,
        0x110 padding_110: u32,
        /// `ItemsToSell` (Xbox PDB).
        0x114 itemsToSell: u32,
        0x118 padding_118: u32,
        /// `bItemsTraded` (Xbox PDB).
        0x11c bItemsTraded: u8,
        0x11d padding_11d: [u8; 3],
    }
}

/// The `ListBox<ItemChange_P>` vtable (`01070890`).
const ITEM_CHANGE_LIST_BOX_VTABLE: u32 = 0x0107_0890;
/// `004459e0` (`thiscall`, `RET 4`): the item data's deleting call, given 1.
/// The byte that keeps item tiles alive when set (`011d8909`).
const KEEP_ITEM_TILES: u32 = 0x011d_8909;
/// `"_num_filtered"`, `"_current_value"`, `"_SetInCode"`, `"_enabled"`.
const NUM_FILTERED_TEXT: u32 = 0x0106_f8d0;
const CURRENT_VALUE_TEXT: u32 = 0x0107_02d8;
const SET_IN_CODE_TEXT: u32 = 0x0107_0250;
const ENABLED_TEXT: u32 = 0x0107_0244;
/// `1.0` (`double`).
const ONE_DOUBLE: u32 = 0x0101_2070;

/// A trait id kept in a function-local static: the guard word (bit `bit` says it has been
/// looked up) and the id.
#[derive(Clone, Copy)]
struct StaticTrait {
    guard: u32,
    bit: u32,
    cache: u32,
    name: u32,
}

/// `Filter`'s `"_num_filtered"` id.
const FILTER_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_9038,
    bit: 1,
    cache: 0x011d_9034,
    name: NUM_FILTERED_TEXT,
};
/// `IsEnabled`'s `"_enabled"` id.
const ENABLED_TRAIT: StaticTrait = StaticTrait {
    guard: 0x011d_9040,
    bit: 1,
    cache: 0x011d_903c,
    name: ENABLED_TEXT,
};

/// The item word of a list node (`006815c0`: the node itself, read as the item).
#[inline(always)]
fn node_item(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// The next node (`00726070`: the word at +4).
#[inline(always)]
fn next_node(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(4))
}

/// The word at +0 (`00559450`), with the null check JIP LN NVSE's game patches add.
#[inline(always)]
fn word_at_0(e: &Engine, at: u32) -> u32 {
    if at == 0 {
        if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
            0
        } else {
            e.mem.u32(0)
        }
    } else {
        e.mem.u32(at)
    }
}

/// The object of an item (`0044ddc0`: the word at +8).
#[inline(always)]
fn item_object(e: &Engine, item: u32) -> u32 {
    e.mem.u32(item.wrapping_add(8))
}

/// The count of an item (`00726070`: the word at +4).
#[inline(always)]
fn item_count(e: &Engine, item: u32) -> u32 {
    e.mem.u32(item.wrapping_add(4))
}

/// The player's process (`008d8520`: the word at +0x68).
#[inline(always)]
fn actor_process(e: &Engine, actor: u32) -> u32 {
    e.mem.u32(actor.wrapping_add(0x68))
}

/// Whether a list is empty (`008256d0`: the words at +4 and +0 are both zero, in that order).
#[inline(always)]
fn list_empty(e: &Engine, at: u32) -> bool {
    e.mem.u32(at.wrapping_add(4)) == 0 && e.mem.u32(at) == 0
}

/// The first node of the embedded list (`this + 4`; the code guards a null `this`).
#[inline(always)]
fn first_node_of(this: Ptr<ListBox>) -> u32 {
    first_node(this.addr())
}

/// Looks the static trait id up the first time (the guard bit is set before
/// `Tile::AddUserTrait(name, -1)` runs, as the code does); returns the id read back.
fn trait_id(e: &mut Engine, which: StaticTrait) -> u32 {
    super::bits(static_trait(
        e,
        which.guard,
        which.bit,
        which.cache,
        which.name,
    ))
}

/// An item tile's index trait (`0xfac`) as the code reads it: the float getter, then
/// `_ftol2`.
fn tile_index(e: &mut Engine, tile: u32) -> i32 {
    let value = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32))
    ));
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
}

/// `00a01350(tile, trait, text, 1)`: sets a string trait.
fn set_string(e: &mut Engine, tile: u32, which: u32, text: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(which),
            crate::word_as(text),
            1u8
        )
    );
}

/// `004a8f20`: the smaller of two signed words (the second when they are equal).
#[inline(always)]
fn smaller(first: u32, second: u32) -> i32 {
    let (a, b) = (
        i32::from_ne_bytes(first.to_ne_bytes()),
        i32::from_ne_bytes(second.to_ne_bytes()),
    );
    if a >= b {
        b
    } else {
        a
    }
}

/// `00647b70`: the larger of two signed integers (the second when they are equal).
#[inline(always)]
fn larger(first: i32, second: i32) -> i32 {
    if first > second {
        first
    } else {
        second
    }
}

/// `0040ebd0`: the smaller of two floats as the exe's `FCOMPP` picks it: `b` unless it is
/// above `a` (so `b` for a NaN).
#[inline(always)]
fn smaller_float(a: f32, b: f32) -> f32 {
    if b > a {
        a
    } else {
        b
    }
}

/// `005ae380`: the non-null items of a `BSSimpleList`, walked through its nodes.
#[inline(always)]
fn list_count(e: &Engine, at: u32) -> u32 {
    let mut count = 0u32;
    let mut node = at;
    while node != 0 {
        if e.mem.u32(node) != 0 {
            count = count.wrapping_add(1);
        }
        node = e.mem.u32(node.wrapping_add(4));
    }
    count
}

/// A setting object's value address (`0043d4d0`): its +4, or the zeroed scratch word.
#[inline(always)]
fn setting_value_address(e: &mut Engine, at: u32) -> u32 {
    const SCRATCH_SETTING: u32 = 0x0120_2800;
    if at == 0 {
        e.mem.set_u32(SCRATCH_SETTING, 0);
        SCRATCH_SETTING
    } else {
        at.wrapping_add(4)
    }
}

// Typed from 00730810
pub fn list_box_item_change_list_box(e: &mut Engine, this: Ptr<ListBox>) -> Ptr<ListBox> {
    typed_call!(
        crate::interface::FAMILY,
        0x0072_40c0,
        crate::interface::menu_manager_p2::fn_007240c0(e, crate::word_as(this))
    );
    super::menu_manager::empty_list(e, this.addr() + 4);
    e.mem.set_u32(this.addr(), ITEM_CHANGE_LIST_BOX_VTABLE);
    e.set(this, ListBox::pScrollBar, 0);
    e.set(this, ListBox::pHighlightedItem, 0);
    e.set(this, ListBox::pContainerRect, 0);
    e.set(this, ListBox::pTemplateName, 0);
    e.set(this, ListBox::usFlags, 0);
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fSavedScrollbarValue, 0.0);
    e.set(this, ListBox::fSavedHighlightIndex, 0.0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    set_flag(e, this.addr(), 0, true);
    typed_call!(
        crate::interface::FAMILY,
        0x0072_1130,
        crate::interface::menu_manager_p2::fn_00721130(e, crate::word_as(this))
    );
    this
}

// Typed from 007308e0
/// The repair guard belongs in `RemoveAll`. At `00730919` destruction reaches it before unregistering the list.
pub fn fn_007308e0(e: &mut Engine, this: Ptr<ListBox>) {
    e.mem.set_u32(this.addr(), ITEM_CHANGE_LIST_BOX_VTABLE);
    typed_call!(
        super::FAMILY,
        0x0073_0950,
        list_box_item_change_remove_all(e, this)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0072_11c0,
        crate::interface::menu_manager_p2::fn_007211c0(e, crate::word_as(this))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + 4))
    );
}

/// Deletes the `ListBoxItem` (`pTile` +0, `data` +4) that `item` reads each time: the
/// tile through its deleting destructor (vtable slot 0, flag 1) unless `KEEP_ITEM_TILES`
/// is set, the data (`004459e0` with 1) when flag bit 1 is set, then the item freed.
fn delete_item(
    e: &mut Engine,
    this: Ptr<ListBox>,
    _in_loop: bool,
    item: impl Fn(&mut Engine) -> u32,
) {
    if e.global::<u8>(KEEP_ITEM_TILES) == 0 {
        let entry = item(e);
        let tile = e.mem.u32(entry);
        if tile != 0 {
            e.vcall(tile, 0, &args![1u32]);
        }
    }
    let has_flag = typed_call!(super::FAMILY, 0x0072_42c0, fn_007242c0(e, this.cast(), 1));
    if has_flag {
        let entry = item(e);
        let data = e.mem.u32(entry + 4);
        if data != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(data),
                    1u32
                )
            );
        }
    }
    let entry = item(e);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(entry))
    );
}

// Typed from 00730950
pub fn list_box_item_change_remove_all(e: &mut Engine, this: Ptr<ListBox>) {
    e.keep_repair_target(this.addr());
    let base = this.addr();
    loop {
        let second = e.mem.u32(base + 8);
        if second == 0 || node_item(e, second) == 0 {
            break;
        }
        let second = e.mem.u32(base + 8);
        let next = next_node(e, second);
        delete_item(e, this, true, |e| {
            let node = e.mem.u32(base + 8);
            node_item(e, node)
        });
        let second = e.mem.u32(base + 8);
        e.mem.set_u32(second.wrapping_add(4), 0);
        let second = e.mem.u32(base + 8);
        if second != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(second), 1u32)
            );
        }
        e.mem.set_u32(base + 8, next);
    }
    if e.mem.u32(base + 4) != 0 {
        delete_item(e, this, false, |e| e.mem.u32(base + 4));
    }
    e.mem.set_u32(base + 4, 0);
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    if e.get(this, ListBox::pContainerRect) != 0 {
        let num_filtered = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(NUM_FILTERED_TEXT))
            )
            .to_ne_bytes(),
        );
        let container = e.get(this, ListBox::pContainerRect);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(container),
                crate::word_as(num_filtered),
                crate::word_as(0.0f32.to_bits()),
                1u8
            )
        );
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0071_ad30,
        crate::interface::item_list_box::list_box_set_total_list_height(e, crate::word_as(this))
    );
    e.set(this, ListBox::pHighlightedItem, 0);
    typed_call!(
        crate::interface::FAMILY,
        0x0071_a740,
        crate::interface::item_list_box::list_box_update_highlight_box_pos(e, crate::word_as(this))
    );
}

// Typed from 00730b80
pub fn list_box_item_change_sort(e: &mut Engine, this: Ptr<ListBox>, compare: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0083_fd60,
        crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
            e,
            Ptr::new(this.addr() + 4),
            compare
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_a670,
        crate::interface::item_list_box::list_box_synchronize(e, crate::word_as(this))
    );
}

// Typed from 00730bb0
pub fn list_box_item_change_filter(e: &mut Engine, this: Ptr<ListBox>, filter: u32) {
    let mut filtered_count = 0i32;
    let mut remembered = -1i32;
    trait_id(e, FILTER_TRAIT);
    e.set(this, ListBox::usNextIndex, 0);
    e.set(this, ListBox::fTotalListHeight, 0.0);
    let mut node = first_node_of(this);
    while node != 0 && node_item(e, node) != 0 {
        let filtered = filter != 0 && {
            let item = node_item(e, node);
            let data = e.mem.u32(item + 4);
            e.call(filter, &args![data]).bool()
        };
        let item = node_item(e, node);
        e.mem.set_u8(item + 8, u8::from(filtered));
        let item = node_item(e, node);
        if e.mem.u8(item + 8) == 0 {
            if remembered >= 0 && i32::from(e.get(this, ListBox::usNextIndex)) == remembered {
                let item = node_item(e, node);
                let tile = e.mem.u32(item);
                e.set(this, ListBox::pHighlightedItem, tile);
            }
            let index = e.get(this, ListBox::usNextIndex);
            e.set(this, ListBox::usNextIndex, index.wrapping_add(1));
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            typed_call!(
                dispatch::FAMILY,
                0x0070_0320,
                dispatch::tile::set_int(e, Ptr::new(tile), 0xfac, i32::from(index))
            );
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            engine_core::typed_call!(crate::interface::FAMILY, 0x007269d0, crate::interface::menu_selection::list_box_init_tile_position(e, crate::word_as(this), crate::word_as(tile)); registers this, tile);
        } else {
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            if tile == e.get(this, ListBox::pHighlightedItem) {
                let item = node_item(e, node);
                let tile = e.mem.u32(item);
                remembered = tile_index(e, tile);
                e.set(this, ListBox::pHighlightedItem, 0);
            }
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            typed_call!(
                dispatch::FAMILY,
                0x0070_0320,
                dispatch::tile::set_int(e, Ptr::new(tile), 0xfac, -1)
            );
            filtered_count += 1;
        }
        node = next_node(e, node);
    }
    let num_filtered = e.mem.u32(FILTER_TRAIT.cache);
    let container = e.get(this, ListBox::pContainerRect);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(container),
            crate::word_as(num_filtered),
            crate::word_as(filtered_count)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_ad30,
        crate::interface::item_list_box::list_box_set_total_list_height(e, crate::word_as(this))
    );
    if e.get(this, ListBox::pHighlightedItem) == 0 && remembered >= 0 {
        let tile = e.vcall(this.addr(), 0x14, &args![remembered, 0u32]).u32();
        e.set(this, ListBox::pHighlightedItem, tile);
    }
    if e.get(this, ListBox::pHighlightedItem) == 0 && remembered >= 0 {
        let tile = typed_call!(super::FAMILY, 0x0073_15b0, fn_007315b0(e, this));
        e.set(this, ListBox::pHighlightedItem, tile);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0071_a740,
        crate::interface::item_list_box::list_box_update_highlight_box_pos(e, crate::word_as(this))
    );
}

// Typed from 00730e20
pub fn list_box_item_change_is_enabled(e: &mut Engine, this: Ptr<ListBox>) -> bool {
    trait_id(e, ENABLED_TRAIT);
    if e.get(this, ListBox::pContainerRect) == 0 {
        return false;
    }
    let enabled = e.mem.u32(ENABLED_TRAIT.cache);
    let container = e.get(this, ListBox::pContainerRect);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(container), crate::word_as(enabled))
    )
}

// Typed from 00730ed0
pub fn list_box_item_change_highlight(e: &mut Engine, this: Ptr<ListBox>, tile: u32) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x0073_0e20,
        list_box_item_change_is_enabled(e, this)
    ) {
        return false;
    }
    if tile != 0 {
        if !typed_call!(
            super::FAMILY,
            0x0072_42f0,
            fn_007242f0(e, this.cast(), tile)
        ) {
            return false;
        }
        let enabled = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(ENABLED_TEXT),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .to_ne_bytes(),
        );
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(enabled))
        ) {
            return false;
        }
    }
    e.set(this, ListBox::pHighlightedItem, tile);
    typed_call!(
        crate::interface::FAMILY,
        0x0071_a740,
        crate::interface::item_list_box::list_box_update_highlight_box_pos(e, crate::word_as(this))
    );
    true
}

// Typed from 00731360
pub fn list_box_item_change_restore_list_state(e: &mut Engine, this: Ptr<ListBox>, focus: u8) {
    if e.get(this, ListBox::pContainerRect) == 0 || e.get(this, ListBox::pScrollBar) == 0 {
        return;
    }
    let saved_value = e.get(this, ListBox::fSavedScrollbarValue);
    let current_value = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(CURRENT_VALUE_TEXT))
        )
        .to_ne_bytes(),
    );
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(scroll_bar),
            crate::word_as(current_value),
            crate::word_as(x87_quiet_bits(saved_value.to_bits())),
            0u8
        )
    );
    let set_in_code = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SET_IN_CODE_TEXT))
        )
        .to_ne_bytes(),
    );
    let scroll_bar = e.get(this, ListBox::pScrollBar);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(scroll_bar),
            crate::word_as(set_in_code),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let count = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::interface::FAMILY,
        0x0071_ae60,
        crate::interface::item_list_box::list_box_num_unfiltered(e, crate::word_as(this))
    ))
    .u32();
    let one: f64 = e.global(ONE_DOUBLE);
    let last = x87_store32(x87_sub(f64::from(count), one));
    let saved_index = e.get(this, ListBox::fSavedHighlightIndex);
    let pair = smaller_float(
        f32::from_bits(x87_quiet_bits(saved_index.to_bits())),
        f32::from_bits(x87_quiet_bits(last)),
    );
    let index = super::low_dword_signed(x87_fistp64_chop(X87Ext::from(f64::from(pair))));
    let index = super::bits(index);
    let tile = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
    let owner = in_place::manager(e);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5860,
        crate::interface::interface_manager::interface_manager_set_current_focus_target(
            e,
            crate::word_as(owner),
            crate::word_as(tile),
            crate::word_as(0xfc3u32),
            crate::word_as(u32::from(focus))
        )
    );
    e.vcall(this.addr(), 0, &args![tile]);
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        return;
    }
    if tile != 0 {
        let container = e.get(this, ListBox::pContainerRect);
        let menu_tile = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3d40,
            crate::dispatch::tile_graph::get_menu_tile(e, crate::word_as(container))
        )
        .addr();
        let menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(menu_tile))
        )
        .addr();
        let value = f64::from(typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfaau32))
        ));
        let item_index = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .u32();
        e.vcall(menu, 0x14, &args![item_index, tile]);
    }
    e.vcall(this.addr(), 0, &args![0u32]);
}

// Typed from 007314c0
pub fn fn_007314c0(e: &mut Engine, this: Ptr<ListBox>, callback: u32, start: i32, end: i32) {
    let mut node = first_node_of(this);
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        let tile = e.mem.u32(item);
        if tile_index(e, tile) >= end {
            return;
        }
        let item = node_item(e, node);
        let tile = e.mem.u32(item);
        if tile_index(e, tile) >= start {
            let item = node_item(e, node);
            let data = e.mem.u32(item + 4);
            let item = node_item(e, node);
            let tile = e.mem.u32(item);
            e.call(callback, &args![tile, data]);
        }
        node = next_node(e, node);
    }
}

// ---- The BarterMenu ----

/// `BarterMenu::pMe` (Xbox PDB static): the menu singleton.
const BARTER_MENU: u32 = 0x011d_8fa4;
/// `BarterMenu::pCurrItem` (Xbox PDB static): the clicked item.
const BARTER_CURRENT_ITEM: u32 = 0x011d_8fa8;
/// The trait ids the constructor looks up, kept in statics: `"_Title"` (`011d8fac`),
/// `"_Value"` (`011d8fb0`), `"_IsBarterSelected"` (`011d8fb4`),
/// `"_IsContainerListSelected"` (`011d8fb8`), `"_ArrowDirection"` (`011d8fbc`).
const TITLE_TRAIT: u32 = 0x011d_8fac;
const VALUE_TRAIT: u32 = 0x011d_8fb0;
const IS_BARTER_SELECTED_TRAIT: u32 = 0x011d_8fb4;
const IS_CONTAINER_LIST_SELECTED_TRAIT: u32 = 0x011d_8fb8;
const ARROW_DIRECTION_TRAIT: u32 = 0x011d_8fbc;
/// A byte static `DoClick` clears and `DoEnter` sets on the item tiles (its name is not
/// confirmed).
const ITEM_ENTERED: u32 = 0x0119_fdb0;
/// The player (`PlayerCharacter *` global) and the data handler (`TESDataHandler *`).
const PLAYER: u32 = 0x011d_ea3c;
const DATA_HANDLER: u32 = 0x011c_3f2c;

/// `BarterMenu`'s vtable (`010706ec`) and its class number.
const BARTER_MENU_VTABLE: u32 = 0x0107_06ec;
const BARTER_MENU_CLASS: u32 = 0x41d;

/// The print function a missing vendor or menu is reported with (`005b5e40`, cdecl).
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// A setting's string (`00403df0`) and value address (`0043d4d0`), `thiscall` on the
/// setting.
/// `00647b70` and `004a8f20` (cdecl, two words each): the discount is passed through the
/// first with -100 and the second with 100.
/// `ActorValueOwner::GetClampedActorValue` (`0066ef20`, `RET 4`) and
/// `GamePlayFormulas::GetBarterMultipliers` (`00649050`, cdecl, three words).
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const SHOW_MESSAGE_BOX: u32 = 0x0070_3e80;
/// `_snprintf`-like formatter (`00406d00`, cdecl, variadic) and copier (`00406d30`,
/// cdecl, three words).
const FORMAT_TEXT: u32 = 0x0040_6d00;
/// `__RTDynamicCast` (`00ec43fb`, cdecl, five words) and its two type descriptors.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE_TYPE: u32 = 0x0118_3108;
const CAST_TARGET_TYPE: u32 = 0x0118_3158;
/// `BGSEntryPoint::HandleEntryPoint` (`005e58f0`, cdecl, variadic).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const ROUND_PAIR: u32 = 0x004b_d510;
/// `ListBox<StartMenu::Option_P>::GetTileFor` (`007a22d0`, the template code the
/// instances share; `RET 4`: the address of an item word).
/// `00406ce0` (cdecl, a `float`, `ST0`).
const ROUND_VALUE: u32 = 0x0040_6ce0;
/// `"%d"` (`01020764`).
const INTEGER_FORMAT: u32 = 0x0102_0764;
/// The amount's alphas: 64.0 (`0101e6ec`) and 255.0 (`01023cd8`).
const DIM_ALPHA: u32 = 0x0101_e6ec;
const FULL_ALPHA: u32 = 0x0102_3cd8;
/// `"_scroll_delta"` (`0106f90c`).
const SCROLL_DELTA_TEXT: u32 = 0x0106_f90c;
/// `BSAudio::GetSoundHandleByName` (`00ad7550`, `RET 0x10`) and `BSSoundHandle::Play`
/// (`00ad8830`, `RET 4`).
const AUDIO_SOUND_BY_NAME: u32 = 0x00ad_7550;
/// The security cookie (`.data`).
const SECURITY_COOKIE: u32 = 0x011c_16bc;
/// `Script::SetActionFlag` (`005ac750`, cdecl, three words).
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `TESDataHandler::RemoveItemBarterContainer` (`0046f640`, `RET 0xc`).
/// `"ITMBottlecapsUp"` (`0107087c`) and `"ITMBottlecapsDown"` (`01070868`).
const CAPS_UP_SOUND: u32 = 0x0107_087c;
const CAPS_DOWN_SOUND: u32 = 0x0107_0868;
/// The language setting (`011c3cb4`), `"ENGLISH"` (`01018348`) and the comparison
/// `00408b20` (cdecl, two strings).
const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
const ENGLISH_TEXT: u32 = 0x0101_8348;
/// The byte that asks `DoIdle` for a list refresh (`011d8fc0`; its name is not
/// confirmed).
const REFRESH_REQUESTED: u32 = 0x011d_8fc0;
const STAT_DT: u32 = 0x004b_e180;
const STAT_DR: u32 = 0x004b_e060;

/// `"Barter menu called with NULL vendor!  Oh, noes!"` (`010707d0`),
/// The barter menu's XML file (`010707b4`), `"MENUS: Barter Menu Creation Failed...
/// Are your menu and art resources up to date?"` (`01070760`), `"BM_CapsLabel"`,
/// `"WeightInfo"`, `"ValueInfo"`, `"CM_list_template"`, `"_NumBartered"`, the two
/// `"Original Container Ref: ..."` formats, `"%s   %d"`, `"_Title"`, `"_Value"`,
/// `"_IsBarterSelected"`, `"_IsContainerListSelected"`, `"_ArrowDirection"`,
/// `"%s (%d)"`, `"_IsEquipped"`, `"--"`, `"%.1f"`, `"%.0f"`.
const NULL_VENDOR_TEXT: u32 = 0x0107_07d0;
const BARTER_MENU_FILE: u32 = 0x0107_07b4;
const CREATION_FAILED_TEXT: u32 = 0x0107_0760;
const CAPS_LABEL_NAME: u32 = 0x0107_074c;
const WEIGHT_INFO_NAME: u32 = 0x0107_0740;
const VALUE_INFO_NAME: u32 = 0x0107_0734;
const LIST_TEMPLATE_NAME: u32 = 0x0107_04d4;
const NUM_BARTERED_TEXT: u32 = 0x0107_0844;
const ORIGINAL_REFERENCE_FORMAT: u32 = 0x0107_0820;
const NO_ORIGINAL_REFERENCE_TEXT: u32 = 0x0107_0800;
const CAPS_FORMAT: u32 = 0x0107_0854;
const TITLE_TEXT: u32 = 0x0106_ed20;
const VALUE_TEXT: u32 = 0x0106_ed18;
const IS_BARTER_SELECTED_TEXT: u32 = 0x0107_06d0;
const IS_CONTAINER_LIST_SELECTED_TEXT: u32 = 0x0107_06b4;
const ARROW_DIRECTION_TEXT: u32 = 0x0107_06a4;
const NAME_COUNT_FORMAT: u32 = 0x0106_eb00;
const IS_EQUIPPED_TEXT: u32 = 0x0107_085c;
const NO_VALUE_TEXT: u32 = 0x0104_7008;
const ONE_DECIMAL_FORMAT: u32 = 0x0102_0768;
const NO_DECIMAL_FORMAT: u32 = 0x0106_ecc8;
/// The doubles 6006.0 (`010704f0`) and 102.0 (`010704e8`) the menu's stacking type is
/// compared with, 0.0 (`01012060`) and 100.0 (`01017a40`); the floats -1.0 (`01012054`)
/// and 0.1 (`0101e2bc`).
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const TENTH_FLOAT: u32 = 0x0101_e2bc;

/// The menu singleton's address.
fn barter_menu(e: &Engine) -> Ptr<BarterMenu> {
    Ptr::new(e.global::<u32>(BARTER_MENU))
}

/// The word of `pTiles` at `index` (`this + 0x28 + 4 * index`).
fn barter_tile(e: &Engine, this: Ptr<BarterMenu>, index: u32) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x28 + 4 * index))
}

/// The item word at a list node (`006815c0`, read), or 0 for a null node or item: the
/// loop condition the code repeats for every `BSSimpleList` walk.
fn walk_item(e: &mut Engine, node: u32) -> u32 {
    if node == 0 {
        0
    } else {
        node_item(e, node)
    }
}

/// The extra data list's first item (`[006815c0(00559450(object))]`), or 0 when the
/// object's first word is null.
fn first_extra(e: &mut Engine, object: u32) -> u32 {
    let list = word_at_0(e, object);
    if list == 0 {
        return 0;
    }
    node_item(e, list)
}

/// [`first_extra`] of a node's item, the item read through the node (`006815c0`) each
/// time, as the code does.
fn node_first_extra(e: &mut Engine, node: u32) -> u32 {
    let item = node_item(e, node);
    if word_at_0(e, item) == 0 {
        return 0;
    }
    let item = node_item(e, node);
    let list = word_at_0(e, item);
    node_item(e, list)
}

// Typed from 0072ceb0
pub fn barter_menu_barter_menu(e: &mut Engine, this: Ptr<BarterMenu>) -> Ptr<BarterMenu> {
    let base = this.addr();
    super::menu_manager::menu_base(e, base);
    e.mem.set_u32(base, BARTER_MENU_VTABLE);
    let player_items = Ptr::new(base + 0xa8);
    typed_call!(
        super::FAMILY,
        0x0073_0810,
        list_box_item_change_list_box(e, player_items)
    );
    let vendor_items = Ptr::new(base + 0xd8);
    typed_call!(
        super::FAMILY,
        0x0073_0810,
        list_box_item_change_list_box(e, vendor_items)
    );
    super::menu_manager::empty_list(e, base + 0x10c);
    super::menu_manager::empty_list(e, base + 0x114);
    for (name, cache) in [
        (TITLE_TEXT, TITLE_TRAIT),
        (VALUE_TEXT, VALUE_TRAIT),
        (IS_BARTER_SELECTED_TEXT, IS_BARTER_SELECTED_TRAIT),
        (
            IS_CONTAINER_LIST_SELECTED_TEXT,
            IS_CONTAINER_LIST_SELECTED_TRAIT,
        ),
        (ARROW_DIRECTION_TEXT, ARROW_DIRECTION_TRAIT),
    ] {
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(name))
            )
            .to_ne_bytes(),
        );
        e.set_global(cache, id);
    }
    e.set_global(BARTER_CURRENT_ITEM, 0u32);
    e.set(this, BarterMenu::plbCurrListbox, 0);
    e.set(this, BarterMenu::iPlayerCaps, 0);
    e.set(this, BarterMenu::iVendorCaps, 0);
    e.set(this, BarterMenu::fBuyMult, 1.0);
    e.set(this, BarterMenu::fSellMult, 1.0);
    e.set(this, BarterMenu::bItemsTraded, 0);
    e.set(this, BarterMenu::ePlayerFilterMode, 0);
    e.set(this, BarterMenu::eVendorFilterMode, 0);
    e.set(this, BarterMenu::eFilterSound, 3);
    this
}

// Typed from 0072d030
/// `BarterMenu::GetClass` (Xbox PDB): the class number `0x41d`.
pub fn barter_menu_get_class(_e: &mut Engine, _this: Ptr<BarterMenu>) -> u32 {
    BARTER_MENU_CLASS
}

// Typed from 0072d070
pub fn barter_menu_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BarterMenu>,
    flags: u32,
) -> Ptr<BarterMenu> {
    typed_call!(super::FAMILY, 0x0072_d0a0, fn_0072d0a0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// Walks a `BSSimpleList<ItemChange *>` from `node`, deleting every item
/// (`004459e0` with 1).
fn delete_list_items(e: &mut Engine, mut node: u32) {
    while walk_item(e, node) != 0 {
        let item = node_item(e, node);
        if item != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
        }
        node = next_node(e, node);
    }
}

// Typed from 0072d0a0
pub fn fn_0072d0a0(e: &mut Engine, this: Ptr<BarterMenu>) {
    let base = this.addr();
    e.mem.set_u32(base, BARTER_MENU_VTABLE);
    if barter_menu(e).addr() != 0 {
        delete_list_items(e, barter_menu(e).addr() + 0x10c);
        delete_list_items(e, barter_menu(e).addr() + 0x114);
        let me = barter_menu(e).addr();
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(me + 0x10c))
        );
        let me = barter_menu(e).addr();
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(me + 0x114))
        );
    }
    let handler = e.global::<u32>(DATA_HANDLER);
    typed_call!(
        crate::forms::FAMILY,
        0x0046_faf0,
        crate::forms::methods::tes_data_handler_clear_barter_container(e, crate::word_as(handler))
    );
    e.set_global(BARTER_MENU, 0u32);
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + 0x114))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + 0x10c))
    );
    typed_call!(
        super::FAMILY,
        0x0073_08e0,
        fn_007308e0(e, Ptr::new(base + 0xd8))
    );
    typed_call!(
        super::FAMILY,
        0x0073_08e0,
        fn_007308e0(e, Ptr::new(base + 0xa8))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 0072d250
/// `BarterMenu::Create` (Xbox PDB, cdecl): opens the barter menu on `vendor` with the
/// discount `discount`. Without a vendor prints `"Barter menu called with NULL
/// vendor!..."` (with 0x12) and answers 0. Deletes an open menu of the class, reads
/// the barter menu's XML file and, for a menu of this class: attaches the tile;
/// without all its tiles (`00796f90`) prints the creation-failed message and answers 0;
/// sets the depth trait `0xfad` to the maximum depth for the stacking types 6006 and 102
/// (trait `0xfa7`); starts the dialogue service, shows tutorial message 0x17, sets up
/// both item lists (`"CM_list_template"`), labels the title tiles from their settings
/// and the five tab tiles that exist (trait `"_Title"`), stores the vendor, the discount
/// bounded by -100 and 100 (`00647b70`, `004a8f20`), a zero transaction amount and the
/// barter multipliers (actor value 0x20 of the player), plays menu sound 0x24, prepares
/// the menu for showing and fills the lists (`0072dc30` with 0). Returns the root tile.
/// A menu of another class is deleted (when it has a tile) and the answer is 0.
pub fn barter_menu_create(e: &mut Engine, vendor: u32, discount: i32) -> u32 {
    let interface = in_place::manager(e);
    if vendor == 0 {
        e.call(PRINT_MESSAGE, &args![0x12u32, NULL_VENDOR_TEXT]);
        return 0;
    }
    let class = typed_call!(super::FAMILY, 0x0072_d6c0, fn_0072d6c0(e));
    let old = in_place::menu_by_class(e, super::low_dword_signed(i64::from(class)));
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let reader = in_place::menus_root(e, interface);
    let root = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(BARTER_MENU_FILE)
        )
    )
    .addr();
    let found = if root != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
        )
        .addr()
    } else {
        0
    };
    e.set_global(BARTER_MENU, found);
    if barter_menu(e).addr() != 0 {
        let me = barter_menu(e).addr();
        let class = e.vcall(me, 0x34, &args![]).u32();
        if class == typed_call!(super::FAMILY, 0x0072_d6c0, fn_0072d6c0(e)) {
            return finish_barter_create(e, root, interface, vendor, discount);
        }
    }
    if barter_menu(e).addr() != 0 {
        let me = barter_menu(e).addr();
        if next_node(e, me) != 0 {
            let me = barter_menu(e).addr();
            if me != 0 {
                e.vcall(me, 0, &args![1u32]);
            }
        }
    }
    0
}

/// The part of [`barter_menu_create`] after a menu of the class was read.
fn finish_barter_create(
    e: &mut Engine,
    root: u32,
    interface: u32,
    vendor: u32,
    discount: i32,
) -> u32 {
    let me = barter_menu(e).addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(me),
            crate::word_as(root),
            crate::word_as(0u32)
        );
        words me, root, 0u32
    );
    let me = barter_menu(e).addr();
    if !typed_call!(
        crate::interface::FAMILY,
        0x0079_6f90,
        crate::interface::map_menu_p2::fn_00796f90(e, crate::word_as(me))
    ) {
        e.call(PRINT_MESSAGE, &args![CREATION_FAILED_TEXT]);
        return 0;
    }
    let kind = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(0xfa7u32))
    ));
    let matches = kind == e.global::<f64>(STACKING_TYPE_ONE) || {
        let again = f64::from(typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(0xfa7u32))
        ));
        again == e.global::<f64>(STACKING_TYPE_TWO)
    };
    if matches {
        let depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(root),
                crate::word_as(0xfadu32),
                crate::word_as(x87_store32(depth)),
                1u8
            )
        );
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0076_3ff0,
        crate::interface::operations::dialog_menu_service_start(e)
    );
    let class = typed_call!(super::FAMILY, 0x0072_d6c0, fn_0072d6c0(e));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8630,
        crate::interface::menu_navigation::tutorial_manager_show_message(
            e,
            crate::word_as(interface.wrapping_add(0x4d4)),
            crate::word_as(0x17u32),
            crate::word_as(class),
            crate::word_as(0x200u32)
        )
    );
    for (list, container) in [(0xa8u32, 0x40u32), (0xd8, 0x54)] {
        let me = barter_menu(e).addr();
        let tile = e.mem.u32(me + container);
        typed_call!(
            crate::interface::FAMILY,
            0x0075_a0d0,
            crate::interface::methods::list_box_unsigned_int_initialize(
                e,
                crate::word_as(me + list),
                crate::word_as(tile),
                crate::word_as(LIST_TEMPLATE_NAME)
            )
        );
    }
    let text = in_place::setting_text(e, 0x011d_4378u32);
    let tile = barter_tile(e, barter_menu(e), 3);
    set_string(e, tile, 0xfc4, text);
    let text = in_place::setting_text(e, 0x011d_25b0u32);
    let label = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3da0,
        crate::dispatch::tile::child_by_name(
            e,
            crate::word_as(root),
            crate::word_as(CAPS_LABEL_NAME)
        )
    )
    .addr();
    set_string(e, label, 0xfc4, text);
    let text = in_place::setting_text(e, 0x011d_26f4u32);
    let tile = barter_tile(e, barter_menu(e), 0xd);
    set_string(e, tile, 0xfc4, text);
    let text = in_place::setting_text(e, 0x011d_33fcu32);
    let tile = barter_tile(e, barter_menu(e), 0x13);
    set_string(e, tile, 0xfc4, text);
    let title = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(TITLE_TEXT))
        )
        .to_ne_bytes(),
    );
    for (name, setting) in [
        (WEIGHT_INFO_NAME, 0x011d_2aa8u32),
        (VALUE_INFO_NAME, 0x011d_26a0),
    ] {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3da0,
            crate::dispatch::tile::child_by_name(e, crate::word_as(root), crate::word_as(name))
        )
        .addr();
        if child != 0 {
            let text = in_place::setting_text(e, setting);
            set_string(e, child, title, text);
        }
    }
    for (offset, setting) in [
        (0x60u32, 0x011d_2c7cu32),
        (0x64, 0x011d_412c),
        (0x68, 0x011d_330c),
        (0x6c, 0x011d_20c4),
        (0x70, 0x011d_396c),
    ] {
        if e.mem.u32(barter_menu(e).addr() + offset) != 0 {
            let text = in_place::setting_text(e, setting);
            let tile = e.mem.u32(barter_menu(e).addr() + offset);
            set_string(e, tile, title, text);
        }
    }
    let me = barter_menu(e);
    e.set(me, BarterMenu::pVendorRef, vendor);
    let low = super::bits(larger(discount, -100));
    let bounded = smaller(low, 100);
    let me = barter_menu(e);
    e.set(me, BarterMenu::iDiscount, bounded);
    let me = barter_menu(e);
    e.set(me, BarterMenu::fTransactionAmount, 0.0);
    let me = barter_menu(e).addr();
    let player = e.global::<u32>(PLAYER);
    let value = e
        .call(
            GET_CLAMPED_ACTOR_VALUE,
            &args![player.wrapping_add(0xa4), 0x20u32],
        )
        .u32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x00649050,
        crate::forms::forms_016::game_play_formulas_get_barter_multipliers(
            e,
            crate::word_as(value),
            crate::word_as(me + 0x94),
            crate::word_as(me + 0x98)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_7280,
        crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
            e,
            crate::word_as(0x24u32)
        )
    );
    let me = barter_menu(e).addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(me),
            crate::word_as(0u32)
        );
        words me, 0u32
    );
    let me = barter_menu(e);
    // `0x72D661` (JIP LN NVSE's `InitBarterMenuHook`, G56, with the fix row on): JIP titles the
    // vendor's tab (`SetFilterModeTitle(pTiles[8])`) before the fill; the answer is not used.
    // One load while off.
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0072_d661, &[me.addr()]);
    }
    typed_call!(super::FAMILY, 0x0072_dc30, fn_0072dc30(e, me, 0));
    root
}

// Typed from 0072d6c0
/// Unnamed (no arguments): the barter menu's class number `0x41d`.
pub fn fn_0072d6c0(_e: &mut Engine) -> u32 {
    BARTER_MENU_CLASS
}

// Typed from 0072d6d0
pub fn fn_0072d6d0(e: &mut Engine) {
    if barter_menu(e).addr() == 0 {
        return;
    }
    let player = e.global::<u32>(PLAYER);
    let process = actor_process(e, player);
    if e.vcall(process, 0x474, &args![1u32]).bool() {
        let player = e.global::<u32>(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0030,
            crate::ai::operations::player_character_update_player_3d(e, crate::word_as(player))
        );
    }
    let mut topic = 0;
    if e.get(barter_menu(e), BarterMenu::bItemsTraded) != 0 {
        topic = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a2d0,
            crate::forms::record_values::tes_topic_get_topic(
                e,
                crate::word_as(5u32),
                crate::word_as(4u32)
            )
        ))
        .u32();
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0076_40a0,
        crate::interface::framed::dialog_menu_service_end(e, crate::word_as(topic))
    );
    let menu_tile = e.get(barter_menu(e), BarterMenu::menuTile);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(menu_tile),
            crate::word_as(0x1772u32),
            crate::word_as(1u32)
        )
    );
    let me = barter_menu(e).addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(me))
    );
}

/// The filter-tab steps of `DoClick` for one side: plays the filter sound, then moves the
/// side's filter mode by `step` (wrapping 0..=5), retitles (`SetFilterModeTitle`) and
/// filters the list (`FilterModeFunc`) until it shows an item or the mode is 0.
fn step_filter_mode(
    e: &mut Engine,
    this: Ptr<BarterMenu>,
    mode: u32,
    title: u32,
    list: u32,
    step: i32,
) {
    let base = this.addr();
    let sound = e.get(this, BarterMenu::eFilterSound);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6f30,
        crate::interface::interface_cpp_p2::interface_play_menu_sound(e, crate::word_as(sound))
    );
    loop {
        let value = e.mem.i32(base + mode).wrapping_add(step);
        e.mem.set_i32(base + mode, value);
        if e.mem.i32(base + mode) < 0 {
            e.mem.set_i32(base + mode, 5);
        } else if e.mem.i32(base + mode) > 5 {
            e.mem.set_i32(base + mode, 0);
        }
        let tile = e.mem.u32(base + title);
        typed_call!(
            super::FAMILY,
            0x0073_01f0,
            barter_menu_set_filter_mode_title(e, this, tile)
        );
        typed_call!(
            super::FAMILY,
            0x0073_0bb0,
            list_box_item_change_filter(e, Ptr::new(base + list), 0x0073_04b0)
        );
        let shown = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::interface::FAMILY,
            0x0071_ae60,
            crate::interface::item_list_box::list_box_num_unfiltered(
                e,
                crate::word_as(base + list)
            )
        ))
        .u32();
        if shown != 0 || e.mem.i32(base + mode) == 0 {
            break;
        }
    }
}

// Typed from 0072d770
pub fn barter_menu_do_click(e: &mut Engine, this: Ptr<BarterMenu>, id: i32, tile: u32) {
    let base = this.addr();
    let mut tile = tile;
    if tile == 0 && (0..0x16).contains(&id) {
        tile = barter_tile(e, this, id as u32);
    }
    match id {
        2..=4 => step_filter_mode(e, this, 0x9c, 0x34, 0xa8, if id != 2 { 1 } else { -1 }),
        7..=9 => step_filter_mode(e, this, 0xa0, 0x48, 0xd8, if id != 7 { 1 } else { -1 }),
        0xd => {
            e.set_global(ITEM_ENTERED, 0u8);
            typed_call!(
                super::FAMILY,
                0x0072_fd10,
                barter_menu_complete_transaction(e, this)
            );
            typed_call!(super::FAMILY, 0x0072_dc30, fn_0072dc30(e, this, 0));
        }
        0x13 => {
            let buying = list_count(e, base + 0x10c);
            let pending = buying != 0 || list_count(e, base + 0x114) != 0;
            if pending {
                let no = in_place::setting_text(e, 0x011d_3684u32);
                let yes = in_place::setting_text(e, 0x011d_34f8u32);
                let text = in_place::setting_text(e, 0x011d_1fa4u32);
                e.call(
                    SHOW_MESSAGE_BOX,
                    &args![
                        0u32,
                        0u32,
                        text,
                        0x0072_db40u32,
                        0u32,
                        0x17u32,
                        x87_store32(0.0),
                        x87_store32(0.0),
                        yes,
                        no,
                        0u32
                    ],
                );
            } else {
                typed_call!(super::FAMILY, 0x0072_d6d0, fn_0072d6d0(e));
            }
        }
        0x17 => {
            if e.global::<u32>(BARTER_CURRENT_ITEM) == 0 || tile == 0 {
                return;
            }
            e.set_global(ITEM_ENTERED, 0u8);
            let item = e.global::<u32>(BARTER_CURRENT_ITEM);
            let count = item_count(e, item) as i32;
            let numbered = u32::from_ne_bytes(
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(NUM_BARTERED_TEXT))
                )
                .to_ne_bytes(),
            );
            let value = f64::from(typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(numbered))
            ));
            let bartered = typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_store32(value)))
            );
            let remaining = count.wrapping_sub(bartered);
            if typed_call!(
                crate::interface::FAMILY,
                0x0070_3d50,
                crate::interface::interface_cpp::interface_is_console_visible(e)
            ) {
                let item = e.global::<u32>(BARTER_CURRENT_ITEM);
                let extra = first_extra(e, item);
                let reference = if extra != 0 {
                    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
                    let list = word_at_0(e, item);
                    let first = node_item(e, list);
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8630,
                        crate::extra_data::access::original_reference(e, crate::word_as(first))
                    )
                } else {
                    0
                };
                if reference != 0 {
                    let id = e.mem.u32(reference.wrapping_add(0xc));
                    let name = e.vcall(reference, 0x130, &args![]).u32();
                    e.call(CONSOLE_PRINT, &args![ORIGINAL_REFERENCE_FORMAT, name, id]);
                } else {
                    e.call(CONSOLE_PRINT, &args![NO_ORIGINAL_REFERENCE_TEXT]);
                }
            } else if let Some(chosen) = jip_quantity_keys(e, remaining) {
                // `0x72D8B4` (JIP LN NVSE's `QttSelectBarterHook`, O9): Ctrl takes one, Shift all
                // not yet bartered, straight to the callback.
                typed_call!(
                    super::FAMILY,
                    0x0072_f6f0,
                    barter_menu_item_select_callback(e, super::low_dword_signed(i64::from(chosen)))
                );
            } else {
                let limit = setting_value_address(e, 0x011d_2418);
                if remaining > e.mem.i32(limit) {
                    let list = e.get(this, BarterMenu::plbCurrListbox);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0073_12e0,
                        crate::interface::map_menu::list_box_bgs_note_save_list_state(
                            e,
                            crate::word_as(list)
                        )
                    );
                    let list = e.get(this, BarterMenu::plbCurrListbox);
                    e.vcall(list, 0, &args![0u32]);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x007a_ba00,
                        crate::interface::quantity_menu::quantity_menu_create(
                            e,
                            crate::word_as(remaining),
                            0x0072_f6f0u32,
                            0x7fff_ffffu32
                        )
                    );
                } else {
                    typed_call!(
                        super::FAMILY,
                        0x0072_f6f0,
                        barter_menu_item_select_callback(e, 1)
                    );
                }
            }
        }
        _ => {}
    }
}

/// JIP LN NVSE's quantity short keys (O9, `bQttSelectShortKeys`, step 3.9 GB-4) at `0x72D8B4` with
/// the count not yet bartered: the count to take without the quantity menu, `None` for the exe's
/// test (and with the switch's bit clear, the only load).
fn jip_quantity_keys(e: &mut Engine, count: i32) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::QTT_SELECT_SHORT_KEYS == 0 {
        return None;
    }
    e.site(0x0072_d8b4, &[count as u32])
}

// Typed from 0072db40
pub fn fn_0072db40(e: &mut Engine) {
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_3fa0,
        crate::interface::interface_cpp::interface_get_message_menu_result(e)
    ) == 0
    {
        typed_call!(super::FAMILY, 0x0072_d6d0, fn_0072d6d0(e));
    }
}

// Typed from 0072db60
pub fn barter_menu_update_caps_labels(e: &mut Engine, this: Ptr<BarterMenu>) {
    let base = this.addr();
    let player = e.global::<u32>(PLAYER);
    let caps = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::ai::FAMILY,
        0x0089_1d70,
        crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(player))
    ))
    .i32();
    e.set(this, BarterMenu::iPlayerCaps, caps);
    let handler = e.global::<u32>(DATA_HANDLER);
    let container = typed_call!(
        crate::interface::FAMILY,
        0x0074_0960,
        crate::interface::caravan_menu::fn_00740960(e, crate::word_as(handler))
    );
    let caps = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_b320,
        crate::forms::inventory_stacks::inventory_changes_get_gold_amount(
            e,
            crate::word_as(container)
        )
    );
    e.set(this, BarterMenu::iVendorCaps, caps);
    // The frame below `EBP`: the buffer is at `EBP - 0x48`.
    e.with_stack(0x48, |e, frame| {
        let buffer = frame.addr();
        for (count, tile) in [(0x8cu32, 0x3cu32), (0x90, 0x50)] {
            let caps = e.mem.u32(base + count);
            let label = in_place::setting_text(e, 0x011d_25b0u32);
            e.call(
                FORMAT_TEXT,
                &args![buffer, 0x40u32, CAPS_FORMAT, label, caps],
            );
            let tile = e.mem.u32(base + tile);
            set_string(e, tile, 0xfc4, buffer);
        }
    });
}

/// One side of `0072dc30`'s refresh for a form: the inventory's items of the group
/// (`GetItemGroup` into the list at `group`), the list's entries for the form removed,
/// then each item the side's first-pass filter keeps added (with its full name) and the
/// others deleted (`004459e0` with 1); the group list is cleared.
fn refresh_group(
    e: &mut Engine,
    this: Ptr<BarterMenu>,
    inventory: u32,
    form: u32,
    group: u32,
    list: u32,
    vendor_side: bool,
) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_4b00,
        crate::forms::inventorychanges::inventory_changes_get_item_group(
            e,
            crate::word_as(inventory),
            crate::word_as(form),
            crate::word_as(group)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0071_a200,
        crate::interface::item_list_box::list_box_remove_item_group(
            e,
            crate::word_as(base + list),
            crate::word_as(form)
        )
    );
    let mut node = group;
    while walk_item(e, node) != 0 {
        let item = node_item(e, node);
        let filtered = if vendor_side {
            typed_call!(
                super::FAMILY,
                0x0072_e6c0,
                barter_menu_vendor_first_pass_filter_func(e, item)
            )
        } else {
            typed_call!(
                super::FAMILY,
                0x0072_e570,
                barter_menu_player_first_pass_filter_func(e, item)
            )
        };
        if !filtered {
            let item = node_item(e, node);
            let name = typed_call!(
                crate::forms::FAMILY,
                0x004b_e2d0,
                crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
            );
            let item = node_item(e, node);
            typed_call!(
                crate::interface::FAMILY,
                0x0071_a320,
                crate::interface::item_list_box::list_box_add_item(
                    e,
                    crate::word_as(base + list),
                    crate::word_as(item),
                    crate::word_as(name),
                    0u32,
                    engine_core::Ptr::new(0)
                )
            );
        } else {
            let item = node_item(e, node);
            if item != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_59e0,
                    crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                        e,
                        crate::word_as(item),
                        1u32
                    )
                );
            }
        }
        node = next_node(e, node);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(group))
    );
}

/// One transaction list of `0072dc30` (`ItemsToBuy` or `ItemsToSell`): for every item
/// (of `form`, or all with a null form) a new `ItemChange` (`operator new(0xc)`,
/// `ItemChange::ItemChange(object, count)`), the item's first extra data added to it
/// (`005ae3d0` on its list, with the local holding it) when there is one, then added to
/// the list `list` with its name and its `"_IsBarterSelected"` trait set to 1.
fn readd_transaction_items(
    e: &mut Engine,
    this: Ptr<BarterMenu>,
    form: u32,
    items: u32,
    list: u32,
) {
    let base = this.addr();
    let mut node = base + items;
    while walk_item(e, node) != 0 {
        let matches = form == 0 || {
            let item = node_item(e, node);
            item_object(e, item) == form
        };
        if matches {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0xcu32)
            )
            .addr();
            let change = if block != 0 {
                let item = node_item(e, node);
                let count = item_count(e, item);
                let item = node_item(e, node);
                let object = item_object(e, item);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c550,
                    crate::forms::component_queries::item_change_item_change(
                        e,
                        crate::word_as(block),
                        crate::word_as(object),
                        crate::word_as(count)
                    )
                )
                .addr()
            } else {
                0
            };
            let extra = node_first_extra(e, node);
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), extra);
                if extra != 0 {
                    let list = word_at_0(e, change);
                    crate::forms::unplaced_a_005::prepend(e, list, local);
                }
            });
            let name = typed_call!(
                crate::forms::FAMILY,
                0x004b_e2d0,
                crate::forms::operations::item_change_get_full_name(e, crate::word_as(change))
            );
            let tile = typed_call!(
                crate::interface::FAMILY,
                0x0071_a320,
                crate::interface::item_list_box::list_box_add_item(
                    e,
                    crate::word_as(base + list),
                    crate::word_as(change),
                    crate::word_as(name),
                    0u32,
                    engine_core::Ptr::new(0)
                )
            )
            .addr();
            let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(selected),
                    crate::word_as(1u32)
                )
            );
        }
        node = next_node(e, node);
    }
}

// Typed from 0072dc30
pub fn fn_0072dc30(e: &mut Engine, this: Ptr<BarterMenu>, form: u32) {
    let base = this.addr();
    let current = e.get(this, BarterMenu::plbCurrListbox);
    if current != 0 {
        let current = e.get(this, BarterMenu::plbCurrListbox);
        if e.vcall(current, 4, &args![]).u32() != 0 {
            let current = e.get(this, BarterMenu::plbCurrListbox);
            typed_call!(
                crate::interface::FAMILY,
                0x0073_12e0,
                crate::interface::map_menu::list_box_bgs_note_save_list_state(
                    e,
                    crate::word_as(current)
                )
            );
        }
    }
    if form != 0 {
        // The frame below `EBP`: the local list is at `EBP - 0x20`.
        e.with_stack(8, |e, group| {
            let group = group.addr();
            super::menu_manager::empty_list(e, group);
            let player = e.global::<u32>(PLAYER);
            let inventory = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_f220,
                crate::forms::component_queries::inventory_changes_get_inventory_changes(
                    e,
                    crate::word_as(player)
                )
            );
            let handler = e.global::<u32>(DATA_HANDLER);
            let container = typed_call!(
                crate::interface::FAMILY,
                0x0074_0960,
                crate::interface::caravan_menu::fn_00740960(e, crate::word_as(handler))
            );
            if inventory != 0 {
                refresh_group(e, this, inventory, form, group, 0xa8, false);
            }
            if container != 0 {
                refresh_group(e, this, container, form, group, 0xd8, true);
            }
            typed_call!(
                crate::scene::FAMILY,
                0x0046_ffb0,
                crate::scene::containers::list_destruct(e, crate::word_as(group))
            );
        });
    } else {
        let handler = e.global::<u32>(DATA_HANDLER);
        let vendor = e.get(this, BarterMenu::pVendorRef);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0046_f310, crate::forms::plugin_loading::create_barter_container(e, crate::word_as(handler), crate::word_as(vendor)); registers handler, vendor);
        let player = e.global::<u32>(PLAYER);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_9ef0,
            crate::interface::item_list_box::fn_00719ef0(
                e,
                crate::word_as(base + 0xa8),
                crate::word_as(player),
                0x0072_e570u32,
                0u32,
                0u32,
                0u8,
                0u8
            )
        );
        let vendor = e.get(this, BarterMenu::pVendorRef);
        typed_call!(
            crate::interface::FAMILY,
            0x0071_9ef0,
            crate::interface::item_list_box::fn_00719ef0(
                e,
                crate::word_as(base + 0xd8),
                crate::word_as(vendor),
                0x0072_e6c0u32,
                0u32,
                0u32,
                0u8,
                1u8
            )
        );
    }
    readd_transaction_items(e, this, form, 0x10c, 0xa8);
    readd_transaction_items(e, this, form, 0x114, 0xd8);
    let player_list = Ptr::new(base + 0xa8);
    let vendor_list = Ptr::new(base + 0xd8);
    typed_call!(
        super::FAMILY,
        0x0073_14c0,
        fn_007314c0(e, player_list, 0x0072_eac0, 0, 0x7fff_ffff)
    );
    typed_call!(
        super::FAMILY,
        0x0073_14c0,
        fn_007314c0(e, player_list, 0x0072_f210, 0, 0x7fff_ffff)
    );
    typed_call!(
        super::FAMILY,
        0x0073_0bb0,
        list_box_item_change_filter(e, player_list, 0x0073_04b0)
    );
    e.vcall(base + 0xa8, 0x20, &args![0x0072_f070u32]);
    typed_call!(
        super::FAMILY,
        0x0073_14c0,
        fn_007314c0(e, vendor_list, 0x0072_f210, 0, 0x7fff_ffff)
    );
    typed_call!(
        super::FAMILY,
        0x0073_0bb0,
        list_box_item_change_filter(e, vendor_list, 0x0073_04b0)
    );
    e.vcall(base + 0xd8, 0x20, &args![0x0072_f070u32]);
    if e.get(this, BarterMenu::plbCurrListbox) == 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        )
    {
        e.set(this, BarterMenu::plbCurrListbox, base + 0xd8);
    }
    if e.get(this, BarterMenu::plbCurrListbox) == 0 {
        typed_call!(
            super::FAMILY,
            0x0072_db60,
            barter_menu_update_caps_labels(e, this)
        );
        return;
    }
    let current = e.get(this, BarterMenu::plbCurrListbox);
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::interface::FAMILY,
        0x0071_ae60,
        crate::interface::item_list_box::list_box_num_unfiltered(e, crate::word_as(current))
    ))
    .u32()
        != 0
    {
        let current = e.get(this, BarterMenu::plbCurrListbox);
        typed_call!(
            super::FAMILY,
            0x0073_1360,
            list_box_item_change_restore_list_state(e, Ptr::new(current), 1)
        );
    } else {
        e.set(this, BarterMenu::eFilterSound, -1);
        let tab = if e.get(this, BarterMenu::plbCurrListbox) != base + 0xa8 {
            9u32
        } else {
            4
        };
        e.vcall(base, 0xc, &args![tab, 0u32]);
        e.set(this, BarterMenu::eFilterSound, 3);
        let current = e.get(this, BarterMenu::plbCurrListbox);
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::interface::FAMILY,
            0x0071_ae60,
            crate::interface::item_list_box::list_box_num_unfiltered(e, crate::word_as(current))
        ))
        .u32()
            != 0
        {
            let current = e.get(this, BarterMenu::plbCurrListbox);
            typed_call!(
                super::FAMILY,
                0x0073_1360,
                list_box_item_change_restore_list_state(e, Ptr::new(current), 1)
            );
        } else {
            let player_side = u32::from(e.get(this, BarterMenu::plbCurrListbox) == base + 0xa8);
            e.vcall(base, 0x10, &args![player_side, 0u32]);
            if typed_call!(
                crate::game_update::FAMILY,
                0x004b_71d0,
                crate::game_update::readers::platform_swap(e)
            ) {
                let current = e.get(this, BarterMenu::plbCurrListbox);
                let tile = typed_call!(
                    crate::dispatch::FAMILY,
                    0x007d_6e90,
                    crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(e, Ptr::new(current))
                );
                let owner = in_place::manager(e);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0071_5860,
                    crate::interface::interface_manager::interface_manager_set_current_focus_target(
                        e,
                        crate::word_as(owner),
                        crate::word_as(tile),
                        crate::word_as(0xfc3u32),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    }
    typed_call!(
        super::FAMILY,
        0x0072_db60,
        barter_menu_update_caps_labels(e, this)
    );
}

// Typed from 0072e370
pub fn barter_menu_do_enter(e: &mut Engine, this: Ptr<BarterMenu>, id: i32, tile: u32) {
    let base = this.addr();
    let mut tile = tile;
    if tile == 0 && (0..0x16).contains(&id) {
        tile = barter_tile(e, this, id as u32);
    }
    match id {
        0 | 1 => {
            let (other, selected, current) = if id == 0 {
                (0xd8u32, 0u32, 0xa8u32)
            } else {
                (0xa8, 1, 0xd8)
            };
            e.vcall(base, 0x14, &args![0x17u32, 0u32]);
            e.vcall(base + other, 0, &args![0u32]);
            let which = e.global::<u32>(IS_CONTAINER_LIST_SELECTED_TRAIT);
            let menu_tile = next_node(e, base);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(menu_tile),
                    crate::word_as(which),
                    crate::word_as(selected)
                )
            );
            e.set(this, BarterMenu::plbCurrListbox, base + current);
        }
        0x17 => {
            e.set_global(ITEM_ENTERED, 1u8);
            if e.get(this, BarterMenu::plbCurrListbox) == 0 {
                let vendor_side = typed_call!(
                    super::FAMILY,
                    0x0072_42f0,
                    fn_007242f0(e, Ptr::new(base + 0xd8), tile)
                );
                e.vcall(base, 0x10, &args![u32::from(vendor_side), 0u32]);
            }
            let current = e.get(this, BarterMenu::plbCurrListbox);
            let item = typed_call!(
                crate::interface::FAMILY,
                0x007a_1910,
                crate::interface::map_menu::fn_007a1910(e, crate::word_as(current))
            );
            e.set_global(BARTER_CURRENT_ITEM, item);
            if e.global::<u32>(BARTER_CURRENT_ITEM) == 0 {
                return;
            }
            let card = barter_tile(e, this, 0x15);
            let item = e.global::<u32>(BARTER_CURRENT_ITEM);
            typed_call!(
                crate::interface::FAMILY,
                0x0070_7e30,
                crate::interface::interface_cpp_p2::interface_populate_item_stats_display(
                    e,
                    crate::word_as(item),
                    crate::word_as(card)
                )
            );
            let card = barter_tile(e, this, 0x15);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(card),
                    crate::word_as(0xfa3u32),
                    crate::word_as(1u32)
                )
            );
            let item = e.global::<u32>(BARTER_CURRENT_ITEM);
            let text = typed_call!(
                crate::forms::FAMILY,
                0x004b_e200,
                crate::forms::component_queries::item_change_get_icon_one(
                    e,
                    crate::word_as(item),
                    0u32
                );
                words item, 0u32;
                unused 1u32
            );
            let description = barter_tile(e, this, 0x14);
            set_string(e, description, 0xfcc, text);
            let description = barter_tile(e, this, 0x14);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(description),
                    crate::word_as(0xfa3u32),
                    crate::word_as(1u32)
                )
            );
        }
        _ => {}
    }
}

// Typed from 0072e530
pub fn barter_menu_do_leave(e: &mut Engine, this: Ptr<BarterMenu>, _unused_1: u32, _unused_2: u32) {
    let card = barter_tile(e, this, 0x15);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(card),
            crate::word_as(0xfa3u32),
            crate::word_as(0u32)
        )
    );
    let description = barter_tile(e, this, 0x14);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(description),
            crate::word_as(0xfa3u32),
            crate::word_as(0u32)
        )
    );
}

/// The tests both first-pass filters end with, on the item's object: a playable biped
/// form (when it is one, `00480d90`), not gold, a cast form (`__RTDynamicCast` from
/// `01183108` to `01183158`) for which `0048cee0` holds, and for objects of type 0x28 and
/// 0x29 their tests (`0047bcf0`, `004c94d0`). Returns the object, the biped form, the
/// cast form and the two typed objects in the exe's order of evaluation.
fn first_pass_inputs(e: &mut Engine, item: u32, object: u32) -> (u32, u32, u32, u32) {
    let biped = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(object))
    )
    .addr();
    let cast = e
        .call(
            RT_DYNAMIC_CAST,
            &args![object, 0u32, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0u32],
        )
        .u32();
    let typed = |e: &mut Engine, kind: u32| {
        let found = item_object(e, item);
        if form_type(e, found) == kind {
            item_object(e, item)
        } else {
            0
        }
    };
    let type_28 = typed(e, 0x28);
    let type_29 = typed(e, 0x29);
    (biped, cast, type_28, type_29)
}

// Typed from 0072e570
pub fn barter_menu_player_first_pass_filter_func(e: &mut Engine, item: u32) -> bool {
    let object = if item != 0 { item_object(e, item) } else { 0 };
    let (biped, cast, type_28, type_29) = first_pass_inputs(e, item, object);
    if object == 0 {
        return true;
    }
    if biped != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x0048_0d90,
            crate::forms::fields::tes_biped_model_form_get_playable(e, crate::word_as(biped))
        )
    {
        return true;
    }
    if e.vcall(object, 0x94, &args![]).bool() {
        return true;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_1f10,
        crate::forms::methods::tes_container_is_gold(e, crate::word_as(object))
    ) {
        return true;
    }
    if cast == 0
        || typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(cast))
        ) == 0
    {
        return true;
    }
    if type_28 != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x0047_bcf0,
            crate::forms::fields::test_bit_7_at_100(e, crate::word_as(type_28))
        )
    {
        return true;
    }
    if type_29 != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x004c_94d0,
            crate::forms::fields::inventorychanges_test_bit_1_at_ac(e, crate::word_as(type_29))
        )
    {
        return true;
    }
    form_type(e, object) == 0x2e
}

/// Whether the vendor does not take items of a service flag: `!0047efe0(004181e0(vendor)
/// + 0x90, flag)`.
fn vendor_refuses(e: &mut Engine, vendor: u32, flag: u32) -> bool {
    // 0072e783 and the other cases: `004181e0` takes no stack word (plain RET); the
    // pushed flag is the word of `0047efe0` (RET 4).
    let services = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(vendor))
    );
    !typed_call!(
        crate::forms::FAMILY,
        0x0047_efe0,
        crate::forms::ai_form::has_service(
            e,
            crate::word_as(services.wrapping_add(0x90)),
            crate::word_as(flag)
        )
    )
}

// Typed from 0072e6c0
pub fn barter_menu_vendor_first_pass_filter_func(e: &mut Engine, item: u32) -> bool {
    let mut filtered = false;
    let me = barter_menu(e);
    let mut vendor = 0;
    if e.get(me, BarterMenu::pVendorRef) != 0 {
        let reference = e.get(barter_menu(e), BarterMenu::pVendorRef);
        if e.vcall(reference, 0x100, &args![]).bool() {
            vendor = e.get(barter_menu(e), BarterMenu::pVendorRef);
        }
    }
    let object = if item != 0 { item_object(e, item) } else { 0 };
    if vendor != 0 {
        let found = item_object(e, item);
        let kind = form_type(e, found);
        match kind {
            0x18 => filtered = vendor_refuses(e, vendor, 2),
            0x19 => filtered = vendor_refuses(e, vendor, 8),
            0x1f | 0x32 | 0x67 => filtered = vendor_refuses(e, vendor, 0x400),
            0x28 | 0x29 => filtered = vendor_refuses(e, vendor, 1),
            0x2e => filtered = true,
            0x31 => {
                filtered = if object != 0
                    && engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_e8a0,
                        crate::forms::inventory_updates::tes_value_form_get_form_value(
                            e,
                            crate::word_as(object)
                        )
                    ) > 0
                {
                    vendor_refuses(e, vendor, 0x400)
                } else {
                    true
                };
            }
            0x2f => {
                let found = item_object(e, item);
                match typed_call!(
                    crate::forms::FAMILY,
                    0x0047_9430,
                    crate::forms::bgs_equip_type::get_equip_type(e, crate::word_as(found))
                ) {
                    10 => filtered = vendor_refuses(e, vendor, 0x20),
                    11 => filtered = vendor_refuses(e, vendor, 0x40),
                    12 => filtered = vendor_refuses(e, vendor, 0x10),
                    13 => filtered = vendor_refuses(e, vendor, 4),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    let (biped, cast, type_28, type_29) = first_pass_inputs(e, item, object);
    if object == 0 {
        return true;
    }
    if biped != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x0048_0d90,
            crate::forms::fields::tes_biped_model_form_get_playable(e, crate::word_as(biped))
        )
    {
        return true;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_1f10,
        crate::forms::methods::tes_container_is_gold(e, crate::word_as(object))
    ) {
        return true;
    }
    if cast == 0
        || typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(cast))
        ) == 0
    {
        return true;
    }
    if type_28 != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x0047_bcf0,
            crate::forms::fields::test_bit_7_at_100(e, crate::word_as(type_28))
        )
    {
        return true;
    }
    if type_29 != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x004c_94d0,
            crate::forms::fields::inventorychanges_test_bit_1_at_ac(e, crate::word_as(type_29))
        )
    {
        return true;
    }
    filtered
}

// Typed from 0072eac0
pub fn barter_menu_remove_stolen_items(e: &mut Engine, _unused_1: u32, item: u32) {
    let mut vendor = 0;
    if e.get(barter_menu(e), BarterMenu::pVendorRef) != 0 {
        let reference = e.get(barter_menu(e), BarterMenu::pVendorRef);
        if e.vcall(reference, 0x100, &args![]).bool() {
            vendor = e.get(barter_menu(e), BarterMenu::pVendorRef);
        }
    }
    // The frame below `EBP`: the list at `EBP - 0x14`, the entry at `EBP - 0x20`, the
    // reference at `EBP - 0x8c` (to `EBP - 0x24`, 0x68 bytes: 0055a2f0 writes +0x64).
    e.with_stack(0x74, |e, frame| {
        let list = frame.addr();
        let entry_local = frame.addr() + 8;
        let reference = frame.addr() + 0xc;
        super::menu_manager::empty_list(e, list);
        let mut node = word_at_0(e, item);
        while walk_item(e, node) != 0 {
            let entry = node_item(e, node);
            e.mem.set_u32(entry_local, entry);
            if vendor != 0
                && typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8660,
                    crate::extra_data::access::ownership(e, crate::word_as(entry))
                ) != 0
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_a2f0,
                    crate::cell_refs::operations::tes_object_refr_tes_object_refr(
                        e,
                        crate::word_as(reference)
                    )
                );
                let owner = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8660,
                    crate::extra_data::access::ownership(e, crate::word_as(entry))
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7ad0,
                    crate::cell_refs::refr_ownership::set_owner(
                        e,
                        crate::word_as(reference),
                        crate::word_as(owner)
                    )
                );
                let global = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8690,
                    crate::extra_data::access::global(e, crate::word_as(entry))
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7b50,
                    crate::cell_refs::refr_ownership::set_global(
                        e,
                        crate::word_as(reference),
                        crate::word_as(global)
                    )
                );
                let rank = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_86c0,
                    crate::extra_data::access::rank(e, crate::word_as(entry))
                ))
                .u32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7bd0,
                    crate::cell_refs::refr_ownership::set_rank(
                        e,
                        crate::word_as(reference),
                        crate::word_as(rank)
                    )
                );
                let object = item_object(e, item);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5690,
                    crate::cell_refs::operations::tes_object_refr_set_object_reference(
                        e,
                        crate::word_as(reference),
                        crate::word_as(object)
                    )
                );
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_85e0,
                    crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                        e,
                        crate::word_as(reference),
                        crate::word_as(vendor),
                        crate::word_as(1u32)
                    )
                ))
                .bool()
                {
                    crate::forms::unplaced_a_005::prepend(e, list, entry_local);
                }
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_a430,
                    crate::cell_refs::object_refr::fn_0055a430(e, crate::word_as(reference))
                );
            }
            node = next_node(e, node);
        }
        let mut node = list;
        while walk_item(e, node) != 0 {
            let count = item_count(e, item) as i32;
            let entry = node_item(e, node);
            let removed = i32::from(typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8770,
                crate::extra_data::access::count(e, crate::word_as(entry))
            ) as i16);
            e.mem.set_u32(
                item.wrapping_add(4),
                super::bits(count.wrapping_sub(removed)),
            );
            let slot = node;
            let extras = word_at_0(e, item);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(extras),
                    crate::word_as(slot)
                )
            );
            node = next_node(e, node);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(list))
        );
    });
}

/// One side of `GetSortValue`: the item's value times the multiplier (1.0 for objects of
/// type 0x6c and 0x74), changed by the discount (`buying`: a positive discount lowers
/// it, else raises it), passed through the barter entry point (0x11, the player, the
/// object, its address), then `004bd510` with 1.0 when `00408860` of it is above 1.0, else
/// with 0.1. Returns the value as stored.
fn sort_side_value(e: &mut Engine, item: u32, value: u32, multiplier: u32, buying: bool) -> u32 {
    let me = barter_menu(e).addr();
    let found = item_object(e, item);
    let special = form_type(e, found) == 0x6c || {
        let found = item_object(e, item);
        form_type(e, found) == 0x74
    };
    let scale = if special {
        x87_store32(1.0)
    } else {
        x87_quiet_bits(e.mem.u32(me + multiplier))
    };
    let mut value = x87_store32(x87_mul(x87_load32(value), x87_m32(scale)));
    let hundred: f64 = e.global(HUNDRED_DOUBLE);
    let one: f64 = e.global(ONE_DOUBLE);
    if e.get(barter_menu(e), BarterMenu::iDiscount) > 0 {
        let discount = e.get(barter_menu(e), BarterMenu::iDiscount);
        let amount = typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(discount))
        );
        let part = x87_div(f64::from(amount), hundred);
        let factor = if buying {
            x87_sub(1.0, part)
        } else {
            x87_add(part, one)
        };
        value = x87_store32(x87_mul(factor, x87_m32(value)));
    } else if e.get(barter_menu(e), BarterMenu::iDiscount) < 0 {
        let discount = e.get(barter_menu(e), BarterMenu::iDiscount);
        let amount = typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(discount))
        );
        let part = x87_div(f64::from(amount), hundred);
        let factor = if buying {
            x87_add(part, one)
        } else {
            x87_sub(1.0, part)
        };
        value = x87_store32(x87_mul(factor, x87_m32(value)));
    }
    if buying {
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), value);
            let found = item_object(e, item);
            let player = e.global::<u32>(PLAYER);
            e.call(
                HANDLE_ENTRY_POINT,
                &args![0x11u32, player, found, local.addr()],
            );
            value = e.mem.u32(local.addr());
        });
    }
    let checked = f64::from(typed_call!(
        crate::magic::FAMILY,
        0x0040_8860,
        crate::magic::effect_setting::float_abs(e, crate::word_as(x87_quiet_bits(value)))
    ));
    // FCOMP against 1.0; TEST AH,0x41; JNZ: the 1.0 pair only when strictly above.
    let bound = if checked > one {
        x87_store32(1.0)
    } else {
        x87_quiet_bits(e.global::<u32>(TENTH_FLOAT))
    };
    let result = e
        .call(ROUND_PAIR, &args![x87_quiet_bits(value), bound])
        .f64();
    x87_store32(result)
}

// Typed from 0072ed00
pub fn barter_menu_get_sort_value(e: &mut Engine, tile: u32, item: u32) -> f32 {
    let value = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_d400,
        crate::forms::inventory_updates::item_change_get_item_value(e, crate::word_as(item))
    ));
    let value = x87_store32(value);
    let original = x87_quiet_bits(value);
    let me = barter_menu(e).addr();
    let vendor_side = typed_call!(
        super::FAMILY,
        0x0072_42f0,
        fn_007242f0(e, Ptr::new(me + 0xd8), tile)
    );
    let selected_trait = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
    let selected = u8::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(selected_trait))
    )) != 0;
    let mut result = x87_store32(0.0);
    // FCOMP against 0.0; TEST AH,5; JP: -1.0 only when the value is below 0.0.
    if x87_load32(value) < e.global::<f64>(ZERO_DOUBLE) {
        result = x87_quiet_bits(e.global::<u32>(MINUS_ONE_FLOAT));
    } else if (vendor_side && !selected) || (!vendor_side && selected) {
        let value = sort_side_value(e, item, value, 0x94, true);
        result = x87_store32(f64::from(typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(value), crate::word_as(original))
        )));
    } else if (vendor_side && selected) || (!vendor_side && !selected) {
        let value = sort_side_value(e, item, value, 0x98, false);
        result = x87_store32(f64::from(smaller_float(
            f32::from_bits(value),
            f32::from_bits(original),
        )));
    }
    f32::from_bits(x87_quiet_bits(result))
}

// Typed from 0072f070
pub fn barter_menu_sort_func(e: &mut Engine, first: u32, second: u32) -> i32 {
    let _first_data = e.mem.u32(first.wrapping_add(4));
    let _second_data = e.mem.u32(second.wrapping_add(4));
    let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
    let first_tile = e.mem.u32(first);
    let first_selected = u8::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(first_tile), crate::word_as(selected))
    )) != 0;
    let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
    let second_tile = e.mem.u32(second);
    let second_selected = u8::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(second_tile), crate::word_as(selected))
    )) != 0;
    if first_selected && !second_selected {
        return -1;
    }
    if !first_selected && second_selected {
        return 1;
    }
    let second_tile = e.mem.u32(second);
    let second_text = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(second_tile), crate::word_as(0xfc4u32))
    )
    .addr();
    let first_tile = e.mem.u32(first);
    let first_text = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(first_tile), crate::word_as(0xfc4u32))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0046_9880,
        crate::dispatch::forward::tesdatahandler_forward_mbscmp(
            e,
            crate::word_as(first_text),
            crate::word_as(second_text)
        )
    )
}

// Typed from 0072f120
pub fn barter_menu_get_transact_item(
    e: &mut Engine,
    _this: Ptr<BarterMenu>,
    list: u32,
    item: u32,
) -> u32 {
    let mut found = 0;
    let mut node = list;
    while found == 0 && walk_item(e, node) != 0 {
        let candidate = node_item(e, node);
        let object = item_object(e, item);
        if object == item_object(e, candidate) {
            let wanted = first_extra(e, item);
            let extra = first_extra(e, candidate);
            if wanted == extra {
                found = candidate;
            }
        }
        node = next_node(e, node);
    }
    found
}

// Typed from 0072f210
pub fn barter_menu_init_func(e: &mut Engine, tile: u32, item: u32) {
    let value = typed_call!(
        super::FAMILY,
        0x0072_ed00,
        barter_menu_get_sort_value(e, tile, item)
    )
    .to_bits();
    let value = x87_quiet_bits(value);
    let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
    let count = if !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(selected))
    ) {
        let me = barter_menu(e);
        let mut transact = typed_call!(
            super::FAMILY,
            0x0072_f120,
            barter_menu_get_transact_item(e, me, me.addr() + 0x10c, item)
        );
        if transact == 0 {
            let me = barter_menu(e);
            transact = typed_call!(
                super::FAMILY,
                0x0072_f120,
                barter_menu_get_transact_item(e, me, me.addr() + 0x114, item)
            );
        }
        let traded = if transact != 0 {
            item_count(e, transact) as i32
        } else {
            0
        };
        let count = (item_count(e, item) as i32).wrapping_sub(traded);
        let traded = if transact != 0 {
            item_count(e, transact)
        } else {
            0
        };
        let numbered = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(NUM_BARTERED_TEXT))
            )
            .to_ne_bytes(),
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(numbered),
                crate::word_as(traded)
            )
        );
        count
    } else {
        item_count(e, item) as i32
    };
    // The frame below `EBP`: the buffer is at `EBP - 0x88`.
    e.with_stack(0x80, |e, buffer| {
        let buffer = buffer.addr();
        // `0x72F33D` (JIP LN NVSE's `ConstructItemEntryNameHook`, G82, with the fix row on; JIP's
        // bytes at `0x72F337` load the count shown first): JIP names the entry ("Name+ (count)")
        // and the exe's block is skipped. One load while off.
        let named = e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
            && e.site(0x0072_f33d, &[tile, item, count as u32]).is_some();
        if !named && count > 1 {
            let name = typed_call!(
                crate::forms::FAMILY,
                0x004b_e2d0,
                crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
            );
            e.call(
                FORMAT_TEXT,
                &args![buffer, 0x80u32, NAME_COUNT_FORMAT, name, count],
            );
            set_string(e, tile, 0xfc4, buffer);
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_ddd0,
            crate::forms::record_streams::item_change_get_worn(
                e,
                crate::word_as(item),
                crate::word_as(0u32)
            )
        ) {
            let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
            if !typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(selected))
            ) {
                let equipped = u32::from_ne_bytes(
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_0940,
                        crate::dispatch::tile_graph::add_user_trait(
                            e,
                            crate::word_as(IS_EQUIPPED_TEXT),
                            crate::word_as(0xffff_ffffu32)
                        )
                    )
                    .to_ne_bytes(),
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile),
                        crate::word_as(equipped),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        let zero: f64 = e.global(ZERO_DOUBLE);
        let one: f64 = e.global(ONE_DOUBLE);
        let shown = x87_load32(value);
        // FCOMP against 0.0; TEST AH,0x41; JP: "--" for a value at most 0.0 (not NaN).
        if shown <= zero {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    0x80u32,
                    crate::word_as(NO_VALUE_TEXT)
                )
            );
        } else {
            let bits = shown.to_bits();
            // TEST AH,0x41 then TEST AH,5: one decimal only above 0.0 and below 1.0.
            let format = if shown > zero && shown < one {
                ONE_DECIMAL_FORMAT
            } else {
                NO_DECIMAL_FORMAT
            };
            e.call(
                FORMAT_TEXT,
                &args![
                    buffer,
                    0x80u32,
                    format,
                    super::low_dword(bits),
                    super::low_dword(bits >> 32)
                ],
            );
        }
        let value_trait = e.global::<u32>(VALUE_TRAIT);
        set_string(e, tile, value_trait, buffer);
    });
    let name = typed_call!(
        crate::forms::FAMILY,
        0x004b_e2d0,
        crate::forms::operations::item_change_get_full_name(e, crate::word_as(item))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_7e10,
        crate::interface::interface_cpp_p2::fn_00707e10(
            e,
            crate::word_as(tile),
            crate::word_as(name)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile),
            crate::word_as(0xfb0u32),
            crate::word_as(x87_store32(0.0)),
            1u8
        )
    );
}

// Typed from 0072f4b0
pub fn barter_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr<BarterMenu>,
    button: i32,
    _unused_2: u32,
) -> bool {
    let base = this.addr();
    let mut handled = false;
    if !(typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(BARTER_MENU_CLASS)
        )
    ) != 0)
    {
        return handled;
    }
    match button {
        3 | 4 => {
            let forward = u32::from(button != 4);
            if e.get(this, BarterMenu::plbCurrListbox) == base + 0xa8 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_12e0,
                    crate::interface::map_menu::list_box_bgs_note_save_list_state(
                        e,
                        crate::word_as(base + 0xa8)
                    )
                );
                e.vcall(base, 0xc, &args![forward * 2 + 2, 0u32]);
                typed_call!(
                    super::FAMILY,
                    0x0073_1360,
                    list_box_item_change_restore_list_state(e, Ptr::new(base + 0xa8), 0)
                );
            } else {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_12e0,
                    crate::interface::map_menu::list_box_bgs_note_save_list_state(
                        e,
                        crate::word_as(base + 0xd8)
                    )
                );
                e.vcall(base, 0xc, &args![forward * 2 + 7, 0u32]);
                typed_call!(
                    super::FAMILY,
                    0x0073_1360,
                    list_box_item_change_restore_list_state(e, Ptr::new(base + 0xd8), 0)
                );
            }
            handled = true;
        }
        0xd | 0xe => {
            let (list, other, side) = if button == 0xd {
                (0xa8u32, 0xd8u32, 0u32)
            } else {
                (0xd8, 0xa8, 1)
            };
            if !typed_call!(
                super::FAMILY,
                0x0073_0e20,
                list_box_item_change_is_enabled(e, Ptr::new(base + list))
            ) && typed_call!(
                crate::interface::FAMILY,
                0x0072_6c40,
                crate::interface::small_units::fn_00726c40(e, crate::word_as(base + list))
            ) != 0
            {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0073_12e0,
                    crate::interface::map_menu::list_box_bgs_note_save_list_state(
                        e,
                        crate::word_as(base + other)
                    )
                );
                e.vcall(base, 0x10, &args![side, 0u32]);
                typed_call!(
                    super::FAMILY,
                    0x0073_1360,
                    list_box_item_change_restore_list_state(e, Ptr::new(base + list), 1)
                );
                handled = true;
            }
        }
        _ => {}
    }
    handled
}

// Typed from 0072f680
pub fn barter_menu_do_wheel_move(e: &mut Engine, this: Ptr<BarterMenu>, id: i32, _unused_2: u32) {
    if id != 3 && id != 8 {
        return;
    }
    let manager = in_place::manager(e);
    let back = if id != 3 { 5u32 } else { 0 };
    if engine_core::typed_call!(
        super::FAMILY,
        0x0070_ec70,
        super::unplaced_a_012::truncated_float_at_44(e, Ptr::new(manager))
    ) < 0
    {
        e.vcall(this.addr(), 0xc, &args![back + 2, 0u32]);
    } else {
        e.vcall(this.addr(), 0xc, &args![back + 4, 0u32]);
    }
}

// Typed from 0072f6f0
pub fn barter_menu_item_select_callback(e: &mut Engine, count: i32) {
    let me = barter_menu(e);
    let current = e.get(me, BarterMenu::plbCurrListbox);
    let tile = typed_call!(
        crate::interface::FAMILY,
        0x007a_22d0,
        crate::interface::lanes::list_box_get_tile_for(
            e,
            crate::word_as(current),
            crate::word_as(BARTER_CURRENT_ITEM)
        )
    )
    .addr();
    if count == 0 || e.global::<u32>(BARTER_CURRENT_ITEM) == 0 || tile == 0 {
        return;
    }
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let value = typed_call!(
        super::FAMILY,
        0x0072_ed00,
        barter_menu_get_sort_value(e, tile, item)
    );
    let me = barter_menu(e);
    let sign = if e.get(me, BarterMenu::plbCurrListbox) == me.addr() + 0xa8 {
        1
    } else {
        -1
    };
    let amount = x87_mul(x87_load32(value.to_bits()), f64::from(sign));
    let amount = x87_mul(amount, f64::from(count));
    let amount = x87_add(amount, x87_m32(e.mem.u32(me.addr() + 0x84)));
    e.set(
        barter_menu(e),
        BarterMenu::fTransactionAmount,
        f32::from_bits(x87_store32(amount)),
    );
    let me = barter_menu(e);
    let vendor_side = u32::from(e.get(me, BarterMenu::plbCurrListbox) == me.addr() + 0xd8);
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let object = item_object(e, item);
    let player = e.global::<u32>(PLAYER);
    typed_call!(
        crate::ai::FAMILY,
        0x008a_ded0,
        crate::ai::actor_melee::play_pickup_sound(
            e,
            crate::word_as(player),
            crate::word_as(object),
            crate::word_as(vendor_side),
            0u8
        )
    );
    let selected = e.global::<u32>(IS_BARTER_SELECTED_TRAIT);
    if typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(selected))
    ) {
        let me = barter_menu(e);
        typed_call!(
            super::FAMILY,
            0x0072_fc30,
            barter_menu_remove_transact_item(e, me, count)
        );
    } else {
        let me = barter_menu(e);
        typed_call!(
            super::FAMILY,
            0x0072_faa0,
            barter_menu_add_transact_item(e, me, count)
        );
    }
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let object = item_object(e, item);
    let me = barter_menu(e);
    typed_call!(super::FAMILY, 0x0072_dc30, fn_0072dc30(e, me, object));
    let me = barter_menu(e).addr();
    let empty = list_empty(e, me + 0x10c) && {
        let me = barter_menu(e).addr();
        list_empty(e, me + 0x114)
    };
    let amount_tile = |e: &Engine| barter_tile(e, barter_menu(e), 0xc);
    let trade_tile = |e: &Engine| barter_tile(e, barter_menu(e), 0xd);
    if empty {
        let tile = trade_tile(e);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfafu32),
                crate::word_as(0u32)
            )
        );
        let tile = amount_tile(e);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa3u32),
                crate::word_as(0u32)
            )
        );
        return;
    }
    let amount_bits = e.mem.u32(barter_menu(e).addr() + 0x84);
    let rounded = e
        .call(ROUND_VALUE, &args![x87_quiet_bits(amount_bits)])
        .f64();
    let whole = typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_store32(rounded)))
    );
    let zero: f64 = e.global(ZERO_DOUBLE);
    let amount = |e: &Engine| x87_load32(e.mem.u32(barter_menu(e).addr() + 0x84));
    // FCOMP against 0.0; TEST AH,0x41; JNZ: 2 only when the amount is above 0.0.
    let arrow = if amount(e) > zero { 2u32 } else { 1 };
    let which = e.global::<u32>(ARROW_DIRECTION_TRAIT);
    let me = barter_menu(e).addr();
    let menu_tile = next_node(e, me);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(menu_tile),
            crate::word_as(which),
            crate::word_as(arrow)
        )
    );
    let vendor_caps = e.get(barter_menu(e), BarterMenu::iVendorCaps);
    let bounded = smaller(super::bits(whole), super::bits(vendor_caps));
    let shown = typed_call!(super::FAMILY, 0x0072_fa60, fn_0072fa60(e, bounded));
    // The frame below `EBP`: the buffer is at `EBP - 0x18`.
    e.with_stack(0x10, |e, buffer| {
        let buffer = buffer.addr();
        e.call(FORMAT_TEXT, &args![buffer, 0x10u32, INTEGER_FORMAT, shown]);
        let value_trait = e.global::<u32>(VALUE_TRAIT);
        let tile = amount_tile(e);
        set_string(e, tile, value_trait, buffer);
    });
    let tile = amount_tile(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(0xfa3u32),
            crate::word_as(1u32)
        )
    );
    let player_caps = |e: &Engine| f64::from(e.get(barter_menu(e), BarterMenu::iPlayerCaps));
    // TEST AH,0x41; JZ: above 0.0 is affordable; else (TEST AH,0x41; JP) NaN is not, and
    // the negated amount must not be above the player's caps (FCOMPP, TEST AH,0x41; JP).
    let affordable = amount(e) > zero || (amount(e) <= zero && -amount(e) <= player_caps(e));
    let dim: u32 = e.global(DIM_ALPHA);
    if affordable {
        let tile = trade_tile(e);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfafu32),
                crate::word_as(1u32)
            )
        );
        let vendor_caps = f64::from(e.get(barter_menu(e), BarterMenu::iVendorCaps));
        // Both TEST AH,0x41; JNZ: dimmed only when the amount is above 0.0 and above the
        // vendor's caps.
        let alpha = if amount(e) > zero && amount(e) > vendor_caps {
            dim
        } else {
            e.global(FULL_ALPHA)
        };
        let tile = amount_tile(e);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa9u32),
                crate::word_as(x87_quiet_bits(alpha)),
                1u8
            )
        );
    } else {
        let tile = trade_tile(e);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfafu32),
                crate::word_as(0u32)
            )
        );
        let tile = amount_tile(e);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa9u32),
                crate::word_as(x87_quiet_bits(dim)),
                1u8
            )
        );
    }
}

/// The transaction list the current side adds to (`ItemsToSell` from the player's
/// list, `ItemsToBuy` from the vendor's) or removes from (the other one).
fn transaction_list(e: &Engine, this: Ptr<BarterMenu>, adding: bool) -> u32 {
    let base = this.addr();
    let player_side = e.get(this, BarterMenu::plbCurrListbox) == base + 0xa8;
    if player_side == adding {
        base + 0x114
    } else {
        base + 0x10c
    }
}

// Typed from 0072faa0
pub fn barter_menu_add_transact_item(e: &mut Engine, this: Ptr<BarterMenu>, count: i32) {
    let list = transaction_list(e, this, true);
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let entry = typed_call!(
        super::FAMILY,
        0x0072_f120,
        barter_menu_get_transact_item(e, this, list, item)
    );
    let _entry_extra = if entry != 0 { first_extra(e, entry) } else { 0 };
    if entry != 0 {
        let total = (item_count(e, entry) as i32).wrapping_add(count);
        e.mem.set_u32(entry.wrapping_add(4), super::bits(total));
        return;
    }
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let extra = if item != 0 { first_extra(e, item) } else { 0 };
    // The frame below `EBP`: the new entry at `EBP - 0x18`, the extra data at `EBP - 0x1c`.
    e.with_stack(8, |e, locals| {
        let entry_local = locals.addr();
        let extra_local = locals.addr() + 4;
        e.mem.set_u32(extra_local, extra);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0xcu32)
        )
        .addr();
        let change = if block != 0 {
            let item = e.global::<u32>(BARTER_CURRENT_ITEM);
            let object = item_object(e, item);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_c550,
                crate::forms::component_queries::item_change_item_change(
                    e,
                    crate::word_as(block),
                    crate::word_as(object),
                    crate::word_as(count)
                )
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(entry_local, change);
        if e.mem.u32(extra_local) != 0 {
            let change = e.mem.u32(entry_local);
            let extras = word_at_0(e, change);
            crate::forms::unplaced_a_005::prepend(e, extras, extra_local);
        }
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::list_append(
                e,
                crate::word_as(list),
                crate::word_as(entry_local)
            )
        );
    });
}

// Typed from 0072fc30
pub fn barter_menu_remove_transact_item(e: &mut Engine, this: Ptr<BarterMenu>, count: i32) {
    let list = transaction_list(e, this, false);
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    let entry = typed_call!(
        super::FAMILY,
        0x0072_f120,
        barter_menu_get_transact_item(e, this, list, item)
    );
    let _entry_extra = first_extra(e, entry);
    let left = (item_count(e, entry) as i32).wrapping_sub(count);
    if left > 0 {
        let left = (item_count(e, entry) as i32).wrapping_sub(count);
        e.mem.set_u32(entry.wrapping_add(4), super::bits(left));
        return;
    }
    // The frame below `EBP`: the entry at `EBP - 0xc`.
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), entry);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(local)
            )
        );
        let entry = e.mem.u32(local.addr());
        if entry != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(entry),
                    1u32
                )
            );
        }
    });
}

/// Plays a sound by name (`BSAudio::GetSoundHandleByName(QInstance(), handle, name,
/// 0x101)`) and destroys the handle (`00483710`). The 0 pushed first (00730061 /
/// 00730109) is not popped by 00ad7550 (`RET 0xc`, past the no-argument getter
/// 00453a70); it is the word `BSSoundHandle::Play` (00ad8830, `RET 4`) reads.
fn play_transaction_sound(e: &mut Engine, name: u32) {
    // The handle at `EBP - 0x5c` (or `- 0x68`), 0xc bytes.
    e.with_stack(0xc, |e, handle| {
        let audio = e.mem.u32(0x011f_6d98);
        let sound = e
            .call(AUDIO_SOUND_BY_NAME, &args![audio, handle, name, 0x101u32])
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
        );
    });
}

// Typed from 0072fd10
pub fn barter_menu_complete_transaction(e: &mut Engine, this: Ptr<BarterMenu>) {
    let base = this.addr();
    // The frame's saved security cookie (pushed at 0072fd2e, the frame's stack
    // top); the frame's `EBP` is modelled by the block below.
    e.with_stack(0xa0, |e, frame| {
        let ebp = frame.addr() + 0xa0;
        let cookie = e.global::<u32>(SECURITY_COOKIE) ^ ebp;
        e.mem.set_u32(ebp - 0x9c, cookie);
        complete_transaction_body(e, this, base);
    });
}

/// The body of [`barter_menu_complete_transaction`].
fn complete_transaction_body(e: &mut Engine, this: Ptr<BarterMenu>, base: u32) {
    let vendor = e.get(this, BarterMenu::pVendorRef);
    let extras = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(vendor))
    );
    let buyer = if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_1400,
        crate::extra_data::followers::merchant_container(e, crate::word_as(extras))
    ) != 0
    {
        let vendor = e.get(this, BarterMenu::pVendorRef);
        let extras = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(vendor)
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_1400,
            crate::extra_data::followers::merchant_container(e, crate::word_as(extras))
        )
    } else {
        e.get(this, BarterMenu::pVendorRef)
    };
    let player = e.global::<u32>(PLAYER);
    let process = actor_process(e, player);
    let weapon = e.vcall(process, 0x14c, &args![]).u32();
    let mut node = base + 0x10c;
    while walk_item(e, node) != 0 {
        let item = node_item(e, node);
        let extra = first_extra(e, item);
        if extra != 0 {
            let vendor = e.get(this, BarterMenu::pVendorRef);
            e.call(SET_ACTION_FLAG, &args![vendor, extra, 0x4000u32]);
        }
        let vendor = e.get(this, BarterMenu::pVendorRef);
        // The seam at the count's read (`0x0072FE3E`, ADR-0016): the script extender's OnSell,
        // the vendor selling the entry's item.
        e.site(0x0072_fe3e, &[item, vendor]);
        let count = item_count(e, item);
        let handler = e.global::<u32>(DATA_HANDLER);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0046_f640, crate::forms::plugin_loading::remove_item_barter_container(e, crate::word_as(handler), crate::word_as(item), crate::word_as(count), crate::word_as(vendor)); registers handler, item, count, vendor);
        if item != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
        }
        node = next_node(e, node);
    }
    let mut node = base + 0x114;
    while walk_item(e, node) != 0 {
        let item = node_item(e, node);
        let extra = first_extra(e, item);
        if extra != 0 {
            let player = e.global::<u32>(PLAYER);
            e.call(SET_ACTION_FLAG, &args![player, extra, 0x4000u32]);
        }
        // The seam at the count's read (`0x0072FF20`, ADR-0016): the script extender's OnSell,
        // the player selling the entry's item.
        let player = e.global::<u32>(PLAYER);
        e.site(0x0072_ff20, &[item, player]);
        let count = item_count(e, item);
        let object = item_object(e, item);
        let player = e.global::<u32>(PLAYER);
        e.vcall(
            player,
            0x17c,
            &args![object, extra, count, 0u32, 0u32, buyer, 0u32, 0u32, 1u32, 0u32],
        );
        if item != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
        }
        node = next_node(e, node);
    }
    let trade = barter_tile(e, barter_menu(e), 0xd);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(trade),
            crate::word_as(0xfafu32),
            crate::word_as(0u32)
        )
    );
    let amount_tile = barter_tile(e, barter_menu(e), 0xc);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(amount_tile),
            crate::word_as(0xfa3u32),
            crate::word_as(0u32)
        )
    );
    let amount_bits = e.mem.u32(base + 0x84);
    let rounded = e
        .call(ROUND_VALUE, &args![x87_quiet_bits(amount_bits)])
        .f64();
    let whole = typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_store32(rounded)))
    );
    let size = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_7d40,
        crate::dispatch::methods::object_get_2(e, crate::word_as(whole))
    ))
    .u32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_5e10,
        crate::forms::record_values::misc_stat_manager_mod_val(
            e,
            crate::word_as(0x27u32),
            crate::word_as(size)
        )
    );
    let zero: f64 = e.global(ZERO_DOUBLE);
    let amount = x87_load32(e.mem.u32(base + 0x84));
    // FCOMP against 0.0: TEST AH,0x41; JNZ, then TEST AH,5; JP.
    if amount > zero {
        // The local `ItemChange` at `EBP - 0x40`.
        e.with_stack(0xc, |e, change| {
            let caps = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, 0xfu32)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_c550,
                crate::forms::component_queries::item_change_item_change(
                    e,
                    crate::word_as(change),
                    crate::word_as(caps),
                    crate::word_as(0u32)
                )
            );
            let inventory = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_f220,
                crate::forms::component_queries::inventory_changes_get_inventory_changes(
                    e,
                    crate::word_as(buyer)
                )
            );
            if inventory != 0 {
                let vendor = e.get(this, BarterMenu::pVendorRef);
                let vendor_caps = e.get(this, BarterMenu::iVendorCaps);
                let bounded = super::bits(smaller(super::bits(whole), super::bits(vendor_caps)));
                let handler = e.global::<u32>(DATA_HANDLER);
                // `0x73005C` (JIP LN NVSE's `BarterSellFixHook`, G64, with the fix row on): JIP's
                // `FixVendorCaps(handler, inventory)` runs before the call (a buyer's caps over
                // 32,767 split into stacks); the answer is not used. One load while off.
                if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                    e.site(0x0073_005c, &[handler, inventory]);
                }
                engine_core::typed_call!(crate::forms::FAMILY, 0x0046_f640, crate::forms::plugin_loading::remove_item_barter_container(e, crate::word_as(handler), crate::word_as(change), crate::word_as(bounded), crate::word_as(vendor)); registers handler, change, bounded, vendor);
            }
            play_transaction_sound(e, CAPS_UP_SOUND);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_c5f0,
                crate::forms::inventory_stacks::release_extra_list(e, crate::word_as(change))
            );
        });
    } else if amount < zero {
        let player = e.global::<u32>(PLAYER);
        let inventory = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(player)
            )
        );
        if inventory != 0 {
            let player = e.global::<u32>(PLAYER);
            typed_call!(
                crate::forms::FAMILY,
                0x004c_b4b0,
                crate::forms::component_queries::inventory_changes_remove_gold(
                    e,
                    crate::word_as(inventory),
                    crate::word_as(player),
                    crate::word_as(whole.wrapping_neg()),
                    crate::word_as(buyer)
                )
            );
        }
        play_transaction_sound(e, CAPS_DOWN_SOUND);
    }
    e.set(barter_menu(e), BarterMenu::fTransactionAmount, 0.0);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(base + 0x10c))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(base + 0x114))
    );
    e.set(this, BarterMenu::bItemsTraded, 1);
    if weapon != 0 {
        let object = item_object(e, weapon);
        let player = e.global::<u32>(PLAYER);
        let inventory = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(player)
            )
        );
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::dispatch::FAMILY,
            0x004c_8f30,
            crate::dispatch::refs::item_count(e, crate::word_as(inventory), crate::word_as(object))
        ))
        .u32()
            == 0
        {
            let player = e.global::<u32>(PLAYER);
            let process = actor_process(e, player);
            e.vcall(process, 0x168, &args![0u32]);
        }
    }
}

// Typed from 007301f0
pub fn barter_menu_set_filter_mode_title(e: &mut Engine, this: Ptr<BarterMenu>, tile: u32) {
    let base = this.addr();
    let mode = if tile == e.mem.u32(base + 0x34) {
        e.get(this, BarterMenu::ePlayerFilterMode)
    } else {
        e.get(this, BarterMenu::eVendorFilterMode)
    };
    let language = in_place::setting_text(e, LANGUAGE_SETTING);
    let foreign = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(language),
            crate::word_as(ENGLISH_TEXT)
        )
    ))
    .u32()
        != 0;
    // The frame below `EBP`: the buffer is at `EBP - 0x110`.
    e.with_stack(0x104, |e, buffer| {
        let buffer = buffer.addr();
        let copy_setting = |e: &mut Engine, setting: u32| {
            let text = in_place::setting_text(e, setting);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    0x104u32,
                    crate::word_as(text)
                )
            );
            if !foreign {
                typed_call!(super::FAMILY, 0x0073_0490, fn_00730490(e, buffer, 0x104));
            }
        };
        match mode {
            0 => {
                if tile == e.mem.u32(base + 0x34) {
                    copy_setting(e, 0x011d_4378);
                } else {
                    let vendor = e.get(this, BarterMenu::pVendorRef);
                    let name = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_d520,
                        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(vendor))
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            crate::word_as(buffer),
                            0x104u32,
                            crate::word_as(name)
                        )
                    );
                }
            }
            1 => copy_setting(e, 0x011d_29b8),
            2 => copy_setting(e, 0x011d_4d50),
            3 => copy_setting(e, 0x011d_40b4),
            4 => copy_setting(e, 0x011d_2acc),
            5 => copy_setting(e, 0x011d_4918),
            _ => {}
        }
        set_string(e, tile, 0xfc4, buffer);
    });
}

// Typed from 007304b0
/// `BarterMenu::FilterModeFunc` (Xbox PDB, cdecl: the item): the item's tile in the
/// player's list (`GetTileFor` with the address of the argument) or else the vendor's,
/// and that side's filter mode (jump table `00730678`): mode 1 keeps type 0x28, 2 types
/// 0x18 and 0x1a, 3 types 0x1d, 0x2f and 0x19, 4 filters out the types 0x28, 0x18, 0x1a,
/// 0x1d, 0x2f, 0x29, 0x19, 0x6c, 0x73 and 0x74, 5 keeps type 0x29; other modes keep
/// everything. A kept item on a tile is still filtered out when its count less the tile's
/// `"_NumBartered"` is at most 0.0. True means filtered out.
pub fn barter_menu_filter_mode_func(e: &mut Engine, item: u32) -> bool {
    // The argument's own stack slot, whose address the code passes on.
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        e.mem.set_u32(argument, item);
        let mut filtered = false;
        let object = item_object(e, item);
        let kind = form_type(e, object);
        let me = barter_menu(e).addr();
        let mut tile = typed_call!(
            crate::interface::FAMILY,
            0x007a_22d0,
            crate::interface::lanes::list_box_get_tile_for(
                e,
                crate::word_as(me + 0xa8),
                crate::word_as(argument)
            )
        )
        .addr();
        let mode = if tile != 0 {
            e.get(barter_menu(e), BarterMenu::ePlayerFilterMode)
        } else {
            let me = barter_menu(e).addr();
            tile = typed_call!(
                crate::interface::FAMILY,
                0x007a_22d0,
                crate::interface::lanes::list_box_get_tile_for(
                    e,
                    crate::word_as(me + 0xd8),
                    crate::word_as(argument)
                )
            )
            .addr();
            e.get(barter_menu(e), BarterMenu::eVendorFilterMode)
        };
        match mode {
            1 => filtered = kind != 0x28,
            2 => filtered = kind != 0x18 && kind != 0x1a,
            3 => filtered = kind != 0x1d && kind != 0x2f && kind != 0x19,
            4 => {
                filtered = matches!(
                    kind,
                    0x28 | 0x18 | 0x1a | 0x1d | 0x2f | 0x29 | 0x19 | 0x6c | 0x73 | 0x74
                );
            }
            5 => filtered = kind != 0x29,
            _ => {}
        }
        if tile != 0 && !filtered {
            let item = e.mem.u32(argument);
            let count = item_count(e, item) as i32;
            let count = f64::from(count);
            let numbered = u32::from_ne_bytes(
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(NUM_BARTERED_TEXT))
                )
                .to_ne_bytes(),
            );
            let bartered = f64::from(typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(numbered))
            ));
            let left = x87_sub(count, bartered);
            // FCOMP against 0.0; TEST AH,0x41; JNP: filtered when at most 0.0 (not NaN).
            filtered = left <= e.global::<f64>(ZERO_DOUBLE);
        }
        filtered
    })
}

// Typed from 00730690
pub fn fn_00730690(e: &mut Engine, now: u8) {
    if now != 0 {
        if barter_menu(e).addr() != 0 {
            let me = barter_menu(e);
            typed_call!(super::FAMILY, 0x0072_dc30, fn_0072dc30(e, me, 0));
        }
        e.set_global(REFRESH_REQUESTED, 0u8);
    } else {
        e.set_global(REFRESH_REQUESTED, 1u8);
    }
}

// Typed from 007306d0
pub fn barter_menu_do_idle(e: &mut Engine, this: Ptr<BarterMenu>) {
    let base = this.addr();
    if e.global::<u8>(REFRESH_REQUESTED) == 1 {
        typed_call!(super::FAMILY, 0x0073_0690, fn_00730690(e, 1));
    }
    if e.global::<u8>(ITEM_ENTERED) == 0 {
        return;
    }
    let item_kind = |e: &mut Engine| {
        let item = e.global::<u32>(BARTER_CURRENT_ITEM);
        let object = item_object(e, item);
        form_type(e, object)
    };
    if e.global::<u32>(BARTER_CURRENT_ITEM) != 0 && item_kind(e) == 0x28 {
        let item = e.global::<u32>(BARTER_CURRENT_ITEM);
        let tiles = [0x60u32, 0x64, 0x68].map(|offset| e.mem.u32(base + offset));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_9790,
            crate::interface::interface_manager_p2::fn_00719790(
                e,
                crate::word_as(tiles[0]),
                crate::word_as(tiles[1]),
                crate::word_as(tiles[2]),
                crate::word_as(item),
                crate::word_as(0u32)
            )
        );
        return;
    }
    if e.global::<u32>(BARTER_CURRENT_ITEM) == 0 || item_kind(e) != 0x18 {
        return;
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    let stat_shown = |e: &mut Engine, getter: u32| {
        if e.global::<u32>(BARTER_CURRENT_ITEM) == 0 {
            return false;
        }
        let item = e.global::<u32>(BARTER_CURRENT_ITEM);
        let object = item_object(e, item);
        let value = e.call(getter, &args![object]).f64();
        // FCOMP against 0.0; TEST AH,0x44; JNP: none only when equal.
        value != zero
    };
    let has_dt = stat_shown(e, STAT_DT);
    let second = if has_dt { e.mem.u32(base + 0x70) } else { 0 };
    let first = if stat_shown(e, STAT_DR) {
        e.mem.u32(base + 0x6c)
    } else {
        0
    };
    let item = e.global::<u32>(BARTER_CURRENT_ITEM);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9790,
        crate::interface::interface_manager_p2::fn_00719790(
            e,
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(0u32),
            crate::word_as(item),
            crate::word_as(0u32)
        )
    );
}

/// Whether a tile's `"_enabled"` trait (looked up by `Tile::AddUserTrait` each time) is
/// true.
fn tile_enabled(e: &mut Engine, tile: u32) -> bool {
    let enabled = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(ENABLED_TEXT),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .to_ne_bytes(),
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(enabled))
    )
}

/// The page step of `GetHighlightTarget`: 0 without a container; otherwise the
/// container's trait `0xfb0` (negated for a page up, `FCHS`) divided (`FDIVR`) by its
/// `"_scroll_delta"`, stored as a `float`, passed with 1.0 to `004bd510` and truncated
/// (`_ftol2`).
fn page_step(e: &mut Engine, this: Ptr<ListBox>, up: bool) -> i32 {
    if e.get(this, ListBox::pContainerRect) == 0 {
        return 0;
    }
    let container = e.get(this, ListBox::pContainerRect);
    let extent = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(container), crate::word_as(0xfb0u32))
    ));
    let numerator = if up { -extent } else { extent };
    let scroll_delta = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SCROLL_DELTA_TEXT))
        )
        .to_ne_bytes(),
    );
    let container = e.get(this, ListBox::pContainerRect);
    let delta = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(
            e,
            crate::word_as(container),
            crate::word_as(scroll_delta)
        )
    ));
    let step = x87_store32(x87_div(numerator, delta));
    let rounded = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_d510,
        crate::forms::inventory_stacks::round_to_multiple(
            e,
            crate::word_as(step),
            crate::word_as(x87_store32(1.0))
        )
    ));
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, rounded)
    ))
    .i32()
}

// Typed from 00730f40
pub fn list_box_item_change_get_highlight_target(
    e: &mut Engine,
    this: Ptr<ListBox>,
    direction: u32,
) -> u32 {
    let mut target = 0u32;
    let step = match direction {
        1 => -1,
        2 => 1,
        0xf => page_step(e, this, true),
        0x10 => page_step(e, this, false),
        _ => 0,
    };
    let searching = typed_call!(
        super::FAMILY,
        0x0073_0e20,
        list_box_item_change_is_enabled(e, this)
    ) && step != 0
        && e.get(this, ListBox::usNextIndex) != 0;
    if searching {
        let last = i32::from(e.get(this, ListBox::usNextIndex)) - 1;
        let mut index = if e.get(this, ListBox::pHighlightedItem) != 0 {
            let highlighted = e.get(this, ListBox::pHighlightedItem);
            let value = f64::from(typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(highlighted),
                    crate::word_as(0xfacu32)
                )
            ));
            let moved = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            ))
            .i32()
            .wrapping_add(step);
            if moved < 0 {
                0
            } else if moved > last {
                last
            } else {
                moved
            }
        } else if step > 0 {
            0
        } else {
            last
        };
        'search: loop {
            let mut node = first_node_of(this);
            while target == 0 && walk_item(e, node) != 0 {
                let item = node_item(e, node);
                let tile = e.mem.u32(item);
                let value = f64::from(typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfacu32)
                    )
                ));
                // FILD index; FUCOMPP; TEST AH,0x44; JP: taken only when equal.
                if f64::from(index) == value {
                    let item = node_item(e, node);
                    target = e.mem.u32(item);
                }
                node = next_node(e, node);
            }
            if target == 0 || tile_enabled(e, target) {
                break;
            }
            target = 0;
            if step > 0 {
                index = index.wrapping_add(1);
                if index > last {
                    index = last - 1;
                    loop {
                        if target != 0 && tile_enabled(e, target) {
                            break 'search;
                        }
                        if index < 0 {
                            break 'search;
                        }
                        target = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
                        index -= 1;
                    }
                }
            }
            if step < 0 {
                index = index.wrapping_sub(1);
                if index < 0 {
                    index = 1;
                    loop {
                        if target != 0 && tile_enabled(e, target) {
                            break 'search;
                        }
                        if index > last {
                            break 'search;
                        }
                        target = e.vcall(this.addr(), 0x14, &args![index, 0u32]).u32();
                        index += 1;
                    }
                }
            }
        }
    }
    if target != e.get(this, ListBox::pHighlightedItem) {
        target
    } else {
        0
    }
}

// Typed from 00731580
pub fn list_box_item_change_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<ListBox>,
    flags: u32,
) -> Ptr<ListBox> {
    typed_call!(super::FAMILY, 0x0073_08e0, fn_007308e0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 007315b0
pub fn fn_007315b0(e: &mut Engine, this: Ptr<ListBox>) -> u32 {
    let count = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::interface::FAMILY,
        0x0071_ae60,
        crate::interface::item_list_box::list_box_num_unfiltered(e, crate::word_as(this))
    ))
    .u32();
    e.vcall(this.addr(), 0x14, &args![count.wrapping_sub(1), 0u32])
        .u32()
}

// Typed from 0072fa60
pub fn fn_0072fa60(e: &mut Engine, value: i32) -> i32 {
    typed_call!(super::FAMILY, 0x0072_fa80, fn_0072fa80(e, value); inline)
}

// Typed from 0072fa80
pub fn fn_0072fa80(e: &mut Engine, value: i32) -> i32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_7d40,
        crate::dispatch::methods::object_get_2(e, crate::word_as(value))
    )
}

// Typed from 00730490
/// Unnamed (`cdecl`, two words): `__strupr_s(text, size)`, its `EAX` returned.
pub fn fn_00730490(e: &mut Engine, text: u32, size: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_bc5b,
        crate::crt::glue::strupr_s(e, crate::word_as(text), crate::word_as(size))
    )
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0072_fa60, fn_0072fa60(i32) -> i32),
        entry!(0x0072_fa80, fn_0072fa80(i32) -> i32),
        entry!(0x0073_0490, fn_00730490(u32, u32) -> u32),
        entry!(
            0x0073_0810,
            list_box_item_change_list_box(Ptr<ListBox>) -> Ptr<ListBox>
        ),
        entry!(0x0073_08e0, fn_007308e0(Ptr<ListBox>)),
        entry!(0x0073_0950, list_box_item_change_remove_all(Ptr<ListBox>)),
        entry!(0x0073_0b80, list_box_item_change_sort(Ptr<ListBox>, u32)),
        entry!(0x0073_0bb0, list_box_item_change_filter(Ptr<ListBox>, u32)),
        entry!(
            0x0073_0e20,
            list_box_item_change_is_enabled(Ptr<ListBox>) -> bool
        ),
        entry!(
            0x0073_0ed0,
            list_box_item_change_highlight(Ptr<ListBox>, u32) -> bool
        ),
        entry!(
            0x0073_1360,
            list_box_item_change_restore_list_state(Ptr<ListBox>, u8)
        ),
        entry!(0x0073_14c0, fn_007314c0(Ptr<ListBox>, u32, i32, i32)),
        entry!(
            0x0072_ceb0,
            barter_menu_barter_menu(Ptr<BarterMenu>) -> Ptr<BarterMenu>
        ),
        entry!(0x0072_d030, barter_menu_get_class(Ptr<BarterMenu>) -> u32),
        entry!(
            0x0072_d070,
            barter_menu_scalar_deleting_destructor(Ptr<BarterMenu>, u32) -> Ptr<BarterMenu>
        ),
        entry!(0x0072_d0a0, fn_0072d0a0(Ptr<BarterMenu>)),
        entry!(0x0072_d250, barter_menu_create(u32, i32) -> u32),
        entry!(0x0072_d6c0, fn_0072d6c0() -> u32),
        entry!(0x0072_d6d0, fn_0072d6d0()),
        entry!(0x0072_d770, barter_menu_do_click(Ptr<BarterMenu>, i32, u32)),
        entry!(0x0072_db40, fn_0072db40()),
        entry!(0x0072_db60, barter_menu_update_caps_labels(Ptr<BarterMenu>)),
        entry!(0x0072_dc30, fn_0072dc30(Ptr<BarterMenu>, u32)),
        entry!(0x0072_e370, barter_menu_do_enter(Ptr<BarterMenu>, i32, u32)),
        entry!(0x0072_e530, barter_menu_do_leave(Ptr<BarterMenu>, u32, u32)),
        entry!(0x0072_e570, barter_menu_player_first_pass_filter_func(u32) -> bool),
        entry!(0x0072_e6c0, barter_menu_vendor_first_pass_filter_func(u32) -> bool),
        entry!(0x0072_eac0, barter_menu_remove_stolen_items(u32, u32)),
        entry!(0x0072_ed00, barter_menu_get_sort_value(u32, u32) -> f32),
        entry!(0x0072_f070, barter_menu_sort_func(u32, u32) -> i32),
        entry!(
            0x0072_f120,
            barter_menu_get_transact_item(Ptr<BarterMenu>, u32, u32) -> u32
        ),
        entry!(0x0072_f210, barter_menu_init_func(u32, u32)),
        entry!(
            0x0072_f4b0,
            barter_menu_do_gamepad(Ptr<BarterMenu>, i32, u32) -> bool
        ),
        entry!(
            0x0072_f680,
            barter_menu_do_wheel_move(Ptr<BarterMenu>, i32, u32)
        ),
        entry!(0x0072_f6f0, barter_menu_item_select_callback(i32)),
        entry!(
            0x0072_faa0,
            barter_menu_add_transact_item(Ptr<BarterMenu>, i32)
        ),
        entry!(
            0x0072_fc30,
            barter_menu_remove_transact_item(Ptr<BarterMenu>, i32)
        ),
        entry!(
            0x0072_fd10,
            barter_menu_complete_transaction(Ptr<BarterMenu>)
        ),
        entry!(
            0x0073_01f0,
            barter_menu_set_filter_mode_title(Ptr<BarterMenu>, u32)
        ),
        entry!(0x0073_04b0, barter_menu_filter_mode_func(u32) -> bool),
        entry!(0x0073_0690, fn_00730690(u8)),
        entry!(0x0073_06d0, barter_menu_do_idle(Ptr<BarterMenu>)),
        entry!(
            0x0073_0f40,
            list_box_item_change_get_highlight_target(Ptr<ListBox>, u32) -> u32
        ),
        entry!(
            0x0073_1580,
            list_box_item_change_scalar_deleting_destructor(Ptr<ListBox>, u32) -> Ptr<ListBox>
        ),
        entry!(0x0073_15b0, fn_007315b0(Ptr<ListBox>) -> u32),
    ]
}
