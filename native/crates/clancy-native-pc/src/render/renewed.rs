//! Programs of ours that were put right after packs with them were made.
//!
//! A pack is made once on the player's PC, which takes minutes, and has our own programs (`shaders/replace`) as they were then. A newer one of these
//! runs in the place of the pack's without a new pack: it binds what the pack's own binds ([`declared`]), so the pack's binding data holds for it.
//! Where the pack's code declares anything else, the pack's runs. A pack made later has them itself.
//!
//! What was put right:
//! * the sorting of tiles for projected decals, translated: with waves of 32 a tile of two objects, one in its upper and one in its lower half,
//!   was taken for one, and whole squares of 8 by 8 pixels lost their stains. Ours; its source is beside it in `shaders/programs`;
//!
//! * the masks of materials, from `shaders/replace`: the surface's specular colour by the game's own curve.
//!
//! The shadows of local lights ([`LAMPS`]), all seven programs of their atlas together: what the lighting reads there is the visibility itself, not its
//! root with the class beside it, which drew the edges of the tiles (`shadow_atlas_byte.hlsli`; origin: NOTICE.md). Their sources are the pack's, which
//! has them as they were: so `CLANCY_NATIVE_LAMP_SHADOWS=0` has the pack's own run.
//!
//! And one that a single kind of PC runs ([`ROUNDS_ON_RADV`]): the program that works out animation graphs in rounds. On AMD cards under
//! vkd3d-proton RADV can read old values between two rounds, which deforms faces; ours keeps the first 4096 words in group memory. Nobody
//! has seen the fault on another PC, and the pack's stays there. Its source is beside it in `shaders/programs`.
//!
//! And one more on a single kind of PC ([`TILED_SHADOWS`]): the sun's shadows by tiles, as the compiler leaves them without its own shortenings
//! (`-Od`, `.plain`). NVIDIA's drivers 616 to 620 run out of memory over the pack's on RTX 50 cards, and there are no shadows then; Clancy's other
//! engine has the same rule.
//!
//! They are made with `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Qstrip_debug -DCLANCY_VIEW_HEAP_SIZE=1000000u -I shaders/replace`
//! from `shaders/replace/<hash>.compute.hlsl`, those with `.tabled` with `-DCLANCY_PACK_TABLES` too, those of [`LAMPS`] with
//! `-DCLANCY_NATIVE_PLAIN_LAMPS`, and `.no-rays` with `#include "no_rays.hlsli"` before all else, as `crates/clancy-native-pack/build.rs` makes them.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use super::desc::Stage;
use super::driver_profile::NVIDIA;
use super::mfg::{Arch, classify_adapter_description};

const AMD: u32 = 0x1002;

/// Compute programs by hash, each in the forms a pack may have it in.
static RENEWED: [(u64, &[&[u8]]); 2] = [
    (0x0e90_505e_ff27_4aa4, &[include_bytes!("../../shaders/programs/0e90505eff274aa4.dxil")]),
    (0xf0c9_1b4d_2578_f5bf, &[include_bytes!("../../shaders/programs/f0c91b4d2578f5bf.tabled.dxil"), include_bytes!("../../shaders/programs/f0c91b4d2578f5bf.dxil")]),
];


/// The temporal resolve of the indirect light.
const RESOLVE: u64 = 0x34fb_51b8_a031_2e82;

/// For cards that trace no rays out of the engine's programs (GTX 16xx, DXR 1.0 only): the same resolve as the pack's
/// `34fb51b8a0312e82` with the shade of what stands in the way of the indirect light and the follow of the light of the frames before
/// (Aura 2.0.0, `shaders/replace/light_creases.hlsli`; GPL-3.0-or-later). It does not zero the diffuse light the way [`GTX_FAST_GI`] does.
static CREASES: Program = (
    RESOLVE,
    &[
        include_bytes!("../../shaders/programs/34fb51b8a0312e82.creases.tabled.dxil"),
        include_bytes!("../../shaders/programs/34fb51b8a0312e82.creases.dxil"),
    ],
);
/// The renderer's card traces no rays out of the engine's ordinary programs.
static NO_RAYS: AtomicBool = AtomicBool::new(false);

/// For AMD cards under Wine alone. (Of the size of a wave it asks nothing: it goes by the group's own numbers, and has no operation on waves.)
static ROUNDS_ON_RADV: (u64, &[&[u8]]) = (0x0aa7_9340_9479_4dbf, &[include_bytes!("../../shaders/programs/0aa7934094794dbf.dxil")]);

/// For RTX 50 cards with NVIDIA's drivers 616 to 620 alone: the pack's, compiled with `-Od`.
static TILED_SHADOWS: Program = (0x191e_caed_66ee_a3b1, &[include_bytes!("../../shaders/programs/191ecaed66eea3b1.plain.dxil")]);

/// For NVIDIA's cards on Windows alone, and not where the driver makes it wrong ([`sun_holds`]).
static SUN_ON_NVIDIA: Program = (0xab54_55fc_6abb_804f, &[include_bytes!("../../shaders/programs/ab5455fc6abb804f.dxil")]);

/// Opt-in fast GI overrides for cards without DXR 1.1 ray tracing (e.g., GTX 16xx), enabled only by `CLANCY_GTX_FAST_GI=1`.
/// They zero diffuse GI because they assume `estimate_raise` replaces it. In practice the estimate history also reads the
/// diffuse GI, so these overrides cause black sky-lit ceilings and flat/over-bright transition zones. The pack's full GI
/// programs run by default:
/// - `34fb51b8a0312e82`: temporal GI resolve (skips diffuse history/nearby/round gathers)
/// - `2dc364df5d3278b8`: opaque probe GI sampler (skips diffuse L2 SH / heightfield / sky / top-4 reservoir)
/// - `940c2635dc1312f4`: SSS/translucent probe GI sampler (skips diffuse L2 SH / back-lit / heightfield / sky)
/// All three preserve the metadata, specular probe, translucent, depth, normal, and half-res outputs.
static GTX_FAST_GI: [Program; 3] = [
    (
        0x34fb_51b8_a031_2e82,
        &[
            include_bytes!("../../shaders/programs/34fb51b8a0312e82.nort.tabled.dxil"),
            include_bytes!("../../shaders/programs/34fb51b8a0312e82.nort.dxil"),
        ],
    ),
    (
        0x2dc3_64df_5d32_78b8,
        &[
            include_bytes!("../../shaders/programs/2dc364df5d3278b8.nort.tabled.dxil"),
            include_bytes!("../../shaders/programs/2dc364df5d3278b8.nort.dxil"),
        ],
    ),
    (
        0x940c_2635_dc13_12f4,
        &[
            include_bytes!("../../shaders/programs/940c2635dc1312f4.nort.tabled.dxil"),
            include_bytes!("../../shaders/programs/940c2635dc1312f4.nort.dxil"),
        ],
    ),
];

macro_rules! lamps {
    ($($hash:literal $name:literal: $one:literal, $other:literal);* $(;)?) => {
        [$(($hash, &[
            include_bytes!(concat!("../../shaders/programs/", $name, $one, ".dxil")),
            include_bytes!(concat!("../../shaders/programs/", $name, $other, ".dxil")),
        ])),*]
    };
}

/// The programs of the lamps' shadow atlas. One of the pack's among these would write what the others do not read: all or none.
static LAMPS: [(u64, &[&[u8]]); 7] = lamps! {
    0x96cc_b14e_f981_fd85 "96ccb14ef981fd85": "", ".no-rays";
    0x0e64_f14f_ae06_0d04 "0e64f14fae060d04": "", ".no-rays";
    0x002e_93a6_cc2a_a355 "002e93a6cc2aa355": "", ".no-rays";
    0xdbdb_f362_9872_7135 "dbdbf36298727135": "", ".no-rays";
    0x07c9_3bfb_77fe_cebb "07c93bfb77fecebb": "", ".no-rays";
    0xb1eb_5db3_61c1_0621 "b1eb5db361c10621": ".tabled", "";
    0xc078_2359_1d4c_66c0 "c07823591d4c66c0": ".tabled", "";
};

/// `CLANCY_NATIVE_LAMP_SHADOWS=0`: the pack's own programs of the lamps' shadows run.
fn plain_lamps() -> bool {
    static IS: OnceLock<bool> = OnceLock::new();
    *IS.get_or_init(|| {
        let is = !is_off(std::env::var("CLANCY_NATIVE_LAMP_SHADOWS").ok().as_deref());
        if !is {
            tracing::info!("PC renderer: the lamps' shadows are the pack's own (CLANCY_NATIVE_LAMP_SHADOWS=0)");
        }
        is
    })
}

/// `CLANCY_GTX_FAST_GI=1`: opt in to the three fast GI overrides that zero diffuse GI. Off by default because the pack's
/// full GI programs are needed for correct sky/bounce light in covered and transitional areas.
fn gtx_fast_gi() -> bool {
    static IS: OnceLock<bool> = OnceLock::new();
    *IS.get_or_init(|| {
        let is = is_on(std::env::var("CLANCY_GTX_FAST_GI").ok().as_deref());
        if is {
            tracing::warn!("PC renderer: CLANCY_GTX_FAST_GI=1: fast GI overrides zero diffuse GI; covered areas can have black ceilings and over-bright, flat lighting");
        }
        is
    })
}

fn is_off(value: Option<&str>) -> bool {
    value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
}

fn is_on(value: Option<&str>) -> bool {
    value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true" | "yes"))
}

/// The renderer's card is AMD's, and this is Wine.
static RADV: AtomicBool = AtomicBool::new(false);
/// It is an RTX 50 with one of the drivers [`TILED_SHADOWS`] is for.
static SHORT_OF_MEMORY: AtomicBool = AtomicBool::new(false);
/// The renderer's card and its driver are such that [`SUN_ON_NVIDIA`] runs.
static SUN: AtomicBool = AtomicBool::new(false);
/// The renderer's card has no DXR 1.1 ray tracing and `CLANCY_GTX_FAST_GI=1` asked for [`GTX_FAST_GI`].
static NO_RAYS_GI: AtomicBool = AtomicBool::new(false);

/// Says what the renderer draws with: the maker of its card, its name and driver (as Windows counts them), whether this is Wine, and whether it traces rays.
/// Before the first program is asked for.
pub(super) fn drawn_with(vendor: u32, name: &str, driver: u64, wine: bool, traces: bool) {
    let short = vendor == NVIDIA && !wine && super::mfg::classify_adapter_description(name) == super::mfg::Arch::Blackwell && runs_out(driver);
    SHORT_OF_MEMORY.store(short, Relaxed);
    if short {
        tracing::info!("PC renderer: an RTX 50 with one of the drivers 616 to 620: the sun's shadows run in the form these can compile");
    }
    RADV.store(is_radv(vendor, wine), Relaxed);
    if is_radv(vendor, wine) {
        tracing::info!("PC renderer: an AMD card under Wine: the animation graphs' program is our own");
    }
    SUN.store(sun_holds(vendor, name, driver, wine), Relaxed);
    NO_RAYS.store(!traces, Relaxed);
    let fast_gi = !traces && gtx_fast_gi();
    NO_RAYS_GI.store(fast_gi, Relaxed);
    if fast_gi {
        tracing::warn!("PC renderer: no hardware DXR 1.1 rays: CLANCY_GTX_FAST_GI=1 is using the fast GI shaders (34fb51b8a0312e82, 2dc364df5d3278b8, 940c2635dc1312f4); unset it to restore the pack's full GI")
    } else if !traces {
        tracing::info!("PC renderer: no hardware DXR 1.1 rays: the light estimate answers the engine's probe rays and the GI resolve runs the creases form (34fb51b8a0312e82)")
    }
}

/// Whether an NVIDIA driver is one of 616.00 to 620.99 (32.0.16.1692 is 616.92).
fn runs_out(driver: u64) -> bool {
    let (build, revision) = ((driver >> 16 & 0xffff) as u32, (driver & 0xffff) as u32);
    revision < 10_000 && (61_600..62_100).contains(&(build % 10 * 10_000 + revision))
}

fn is_radv(vendor: u32, wine: bool) -> bool {
    vendor == AMD && wine
}

/// NVIDIA's compiler of the drivers 616 to 620 makes this program wrong for Blackwell cards.
/// Under Wine another compiler makes it, and nobody has looked.
fn sun_holds(vendor: u32, name: &str, driver: u64, wine: bool) -> bool {
    // (32.0.16.2147 is NVIDIA's 621.47.)
    let (build, revision) = (driver >> 16 & 0xffff, driver & 0xffff);
    let wrong = driver == 0 || (61600..62100).contains(&(build % 10 * 10_000 + revision));
    vendor == NVIDIA && !wine && !(wrong && classify_adapter_description(name) == Arch::Blackwell)
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

/// A part of a program's container.
fn part<'a>(code: &'a [u8], name: &[u8; 4]) -> Option<&'a [u8]> {
    let parts = word(code, 28)?.min(64) as usize;
    let part = (0..parts).filter_map(|i| word(code, 32 + 4 * i)).map(|at| at as usize).find(|&at| code.get(at..at + 4) == Some(name))?;
    code.get(part + 8..part + 8 + word(code, part + 4)? as usize)
}

/// Whether a program wants a card that traces rays out of it (`D3D_SHADER_REQUIRES_RAYTRACING_TIER_1_1`). A pack for a card without has none.
fn traces(code: &[u8]) -> bool {
    part(code, b"SFI0").and_then(|wants| word(wants, 0)).is_some_and(|wants| wants & 0x10_0000 != 0)
}

/// Kind, space, first and last register of everything a program declares to bind (the `PSV0` part of its container), in order.
fn declared(code: &[u8]) -> Option<Vec<[u32; 4]>> {
    let data = part(code, b"PSV0")?;
    let list = 4 + word(data, 0)? as usize;
    let count = word(data, list)? as usize;
    if count == 0 {
        return Some(Vec::new());
    }
    let size = word(data, list + 4)? as usize;
    let mut all = (0..count)
        .map(|n| {
            let at = list + 8 + n * size;
            Some([word(data, at)?, word(data, at + 4)?, word(data, at + 8)?, word(data, at + 12)?])
        })
        .collect::<Option<Vec<_>>>()?;
    all.sort_unstable();
    Some(all)
}

/// The newer code for program `hash`, of which a pack has `code`.
pub(super) fn of(hash: u64, stage: Stage, code: &[u8]) -> Option<&'static [u8]> {
    on(here(), hash, stage, code)
}

/// Another name when other programs of ours run in the place of the pack's: what was compiled of those before is of no use, and the pack's file says
/// nothing of it.
pub(super) fn named() -> super::compiled::Name {
    named_by(here())
}

type Program = (u64, &'static [&'static [u8]]);

/// Those for this PC.
fn here() -> impl Iterator<Item = &'static Program> {
    all(RADV.load(Relaxed), plain_lamps())
        .chain(SHORT_OF_MEMORY.load(Relaxed).then_some(&TILED_SHADOWS))
        .chain(SUN.load(Relaxed).then_some(&SUN_ON_NVIDIA))
        .chain(NO_RAYS_GI.load(Relaxed).then_some(GTX_FAST_GI.as_slice()).into_iter().flatten())
        .chain((NO_RAYS.load(Relaxed) && !NO_RAYS_GI.load(Relaxed)).then_some(&CREASES))
}

/// Those that run in the place of the pack's.
fn all(radv: bool, lamps: bool) -> impl Iterator<Item = &'static Program> {
    RENEWED.iter().chain(radv.then_some(&ROUNDS_ON_RADV)).chain(lamps.then_some(&LAMPS).into_iter().flatten())
}

fn named_by<'a>(programs: impl Iterator<Item = &'a (u64, &'a [&'a [u8]])>) -> super::compiled::Name {
    use super::compiled::{NAMELESS, name};
    programs.fold(NAMELESS, |of, (hash, forms)| forms.iter().fold(name(of, &hash.to_le_bytes()), |of, form| name(of, blake3::hash(form).as_bytes())))
}

fn on(mut all: impl Iterator<Item = &'static Program>, hash: u64, stage: Stage, code: &[u8]) -> Option<&'static [u8]> {
    if stage != Stage::Compute {
        return None;
    }
    let forms = all.find(|r| r.0 == hash)?.1;
    let there = declared(code)?;
    forms.iter().copied().find(|new| declared(new).as_ref() == Some(&there) && (traces(code) || !traces(new)))
}

#[cfg(test)]
mod lamps;
#[cfg(test)]
mod leaves;
#[cfg(test)]
mod nearby;
#[cfg(test)]
mod rounds;
#[cfg(test)]
mod skin;
#[cfg(test)]
mod sun;
#[cfg(test)]
mod tiles;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_program_takes_the_place_of_one_that_binds_the_same() {
        for &(hash, forms) in all(false, true) {
            for (n, form) in forms.iter().enumerate() {
                assert!(form.starts_with(b"DXBC") && u32::from_le_bytes(form[24..28].try_into().unwrap()) as usize == form.len(), "{hash:016x}");
                assert!(!declared(form).unwrap().is_empty());
                // Each form for its own kind of pack, whatever else is in the code there.
                assert_eq!(of(hash, Stage::Compute, form).unwrap().as_ptr(), forms[n].as_ptr(), "{hash:016x}");
            }
            assert!(of(hash, Stage::Pixel, forms[0]).is_none());
        }
    }

    /// The shadows of local lights trace. In a pack for a card without rays that program does not, and stays, though it may bind the same.
    #[test]
    fn a_program_that_traces_takes_no_place_of_one_that_does_not() {
        let tracing: Vec<_> = LAMPS.iter().filter(|(_, forms)| traces(forms[0])).collect();
        assert_eq!(tracing.len(), 5);
        for (hash, forms) in tracing {
            let mut without = forms[0].to_vec();
            let wants = part(&without, b"SFI0").unwrap().as_ptr() as usize - without.as_ptr() as usize;
            without[wants + 2] &= !0x10;
            assert!(!traces(&without) && declared(&without) == declared(forms[0]));
            // (With no ray it binds other things, which has the form for that kind of pack taken.)
            assert!(of(*hash, Stage::Compute, &without).is_none() && of(*hash, Stage::Compute, forms[0]).is_some(), "{hash:016x}");
        }
    }

    #[test]
    fn the_drivers_that_run_out_of_memory_are_known_by_their_number() {
        let version = |build: u64, revision: u64| 32 << 48 | build << 16 | revision;
        for (build, revision, is) in [(16, 1599, false), (16, 1600, true), (16, 1692, true), (16, 2099, true), (16, 2100, false), (16, 2147, false), (15, 9144, false), (0, 0, false)] {
            assert_eq!(runs_out(version(build, revision)), is, "{build} {revision}");
        }
        // One form, which binds something, and nobody gets it unless the card was said.
        let (hash, forms) = TILED_SHADOWS;
        assert!(!declared(forms[0]).unwrap().is_empty() && of(hash, Stage::Compute, forms[0]).is_none());
        assert!(on([&TILED_SHADOWS].into_iter(), hash, Stage::Compute, forms[0]).is_some());
        assert_ne!(named_by(all(false, true).chain([&TILED_SHADOWS])), named_by(all(false, true)));
    }

    #[test]
    fn the_graphs_program_is_ours_on_an_amd_card_under_wine_alone() {
        let (hash, forms) = ROUNDS_ON_RADV;
        for (vendor, wine, ours) in [(AMD, true, true), (AMD, false, false), (0x10de, true, false), (0x10de, false, false), (0x8086, true, false), (0, true, false)] {
            assert_eq!(is_radv(vendor, wine), ours, "{vendor:#x} {wine}");
            let new = on(all(is_radv(vendor, wine), true), hash, Stage::Compute, forms[0]);
            assert_eq!(new.map(<[u8]>::as_ptr), ours.then_some(forms[0].as_ptr()), "{vendor:#x} {wine}");
            // The others do not ask for the card.
            assert!(RENEWED.iter().all(|(hash, forms)| on(all(is_radv(vendor, wine), true), *hash, Stage::Compute, forms[0]).is_some()));
        }
        // Nobody has said which card it is (and none of these tests does): the pack's.
        assert!(of(hash, Stage::Compute, forms[0]).is_none());
        // Not where the pack's binds anything else, and not in another stage.
        assert!(on(all(true, true), hash, Stage::Compute, RENEWED[0].1[0]).is_none() && on(all(true, true), hash, Stage::Pixel, forms[0]).is_none());
    }

    /// What the converter's own binds in a pack for any card: the words, the constants of its table at a register, the tables' lists.
    #[test]
    fn the_graphs_program_binds_what_the_packs_does() {
        assert_eq!(declared(ROUNDS_ON_RADV.1[0]).unwrap(), [[2, 0, 0, 0], [2, 1, 128, 128], [4, 1, 252, 252]]);
    }

    /// On NVIDIA's Blackwell cards the drivers 616 to 620 are said to make it wrong: there, and wherever nobody has seen it, the pack's runs.
    #[test]
    fn the_suns_program_is_ours_on_nvidias_cards_with_a_driver_that_makes_it_right() {
        let of = |n: u64| 32 << 48 | (10 + n / 10_000) << 16 | n % 10_000;
        for (vendor, name, driver, wine, ours) in [
            (NVIDIA, "NVIDIA GeForce RTX 3060 Ti", of(62147), false, true),
            (NVIDIA, "NVIDIA GeForce RTX 3060 Ti", of(61742), false, true),
            (NVIDIA, "NVIDIA GeForce RTX 4070 Ti", of(61742), false, true),
            (NVIDIA, "NVIDIA RTX 5000 Ada Generation", of(61742), false, true),
            (NVIDIA, "NVIDIA GeForce RTX 5070", of(61599), false, true),
            (NVIDIA, "NVIDIA GeForce RTX 5070", of(61600), false, false),
            (NVIDIA, "NVIDIA GeForce RTX 5090 Laptop GPU", of(61742), false, false),
            (NVIDIA, "NVIDIA RTX PRO 6000 Blackwell Workstation Edition", of(62099), false, false),
            (NVIDIA, "NVIDIA GeForce RTX 5070", of(62100), false, true),
            // (A driver that does not say which it is.)
            (NVIDIA, "NVIDIA GeForce RTX 5070", 0, false, false),
            (NVIDIA, "NVIDIA GeForce RTX 3060 Ti", of(62147), true, false),
            (AMD, "AMD Radeon RX 9070 XT", of(62147), false, false),
            (0x8086, "Intel(R) Arc(TM) B580 Graphics", of(62147), false, false),
        ] {
            assert_eq!(sun_holds(vendor, name, driver, wine), ours, "{name} {driver:#x} {wine}");
        }
        let (hash, forms) = SUN_ON_NVIDIA;
        assert_eq!(on(std::iter::once(&SUN_ON_NVIDIA), hash, Stage::Compute, forms[0]).map(<[u8]>::as_ptr), Some(forms[0].as_ptr()));
        assert!(on(all(true, false), hash, Stage::Compute, forms[0]).is_none());
        // Nobody has said which card it is (and none of these tests does): the pack's.
        assert!(super::of(hash, Stage::Compute, forms[0]).is_none());
    }

    #[test]
    fn gtx_fast_gi_is_opt_in() {
        for value in [None, Some(""), Some("0"), Some("off"), Some("false"), Some("no"), Some("2")] {
            assert!(!is_on(value), "{value:?}");
        }
        for value in [Some("1"), Some("on"), Some("ON"), Some(" true "), Some("yes")] {
            assert!(is_on(value), "{value:?}");
        }
    }

    #[test]
    fn gtx_fast_gi_shaders_are_valid_dxbc_and_declare_bindings() {
        for &(hash, forms) in &GTX_FAST_GI {
            assert_eq!(forms.len(), 2, "{hash:016x} must have tabled and untabled forms");
            for (n, form) in forms.iter().enumerate() {
                assert!(
                    form.starts_with(b"DXBC") && u32::from_le_bytes(form[24..28].try_into().unwrap()) as usize == form.len(),
                    "{hash:016x} form {n}"
                );
                assert!(!declared(form).unwrap().is_empty(), "{hash:016x} form {n}");
                assert_eq!(
                    on(GTX_FAST_GI.iter(), hash, Stage::Compute, form).unwrap().as_ptr(),
                    form.as_ptr(),
                    "{hash:016x} form {n}"
                );
            }
            assert!(on(GTX_FAST_GI.iter(), hash, Stage::Pixel, forms[0]).is_none());
        }
    }

    /// The creases resolve replaces the pack's `34fb51b8a0312e82` on cards without rays. It must bind
    /// exactly as the pack's form does: the fast GI form of the same program was built to do so.
    #[test]
    fn gtx_creases_resolve_binds_as_the_pack_and_the_fast_gi_forms_do() {
        let (hash, forms) = CREASES;
        assert_eq!(hash, RESOLVE);
        assert_eq!(forms.len(), 2, "creases must have tabled and untabled forms");
        for (n, form) in forms.iter().enumerate() {
            assert!(
                form.starts_with(b"DXBC") && u32::from_le_bytes(form[24..28].try_into().unwrap()) as usize == form.len(),
                "creases form {n}"
            );
            assert_eq!(declared(form), declared(GTX_FAST_GI[0].1[n]), "creases form {n} must bind as the pack's resolve");
            assert_eq!(
                on(std::iter::once(&CREASES), hash, Stage::Compute, form).unwrap().as_ptr(),
                form.as_ptr(),
                "creases form {n}"
            );
        }
    }

    /// When `CLANCY_TEST_PACK` points to a real `render.pack` on a D3D12 GPU, verifies that all 3
    /// `GTX_FAST_GI` overrides match `declared()` against the pack's real entries and compile cleanly
    /// into real D3D12 compute PSOs against the pack's exact root signatures with 0 debug complaints.
    #[test]
    fn gtx_fast_gi_matches_real_pack_and_compiles_on_gpu() {
        let Some(path) = std::env::var_os("CLANCY_TEST_PACK") else { return };
        let Some(gpu) = super::super::testgpu::Gpu::get() else { return };
        let pack = super::super::pack::Pack::open(std::path::Path::new(&path)).expect("open render.pack");
        for &(hash, _) in &GTX_FAST_GI {
            let prog = pack.program(hash, Stage::Compute).expect("program in render.pack");
            let ours = on(GTX_FAST_GI.iter(), hash, Stage::Compute, &prog.code)
                .unwrap_or_else(|| panic!("GTX_FAST_GI {hash:016x} did not match render.pack PSV0 bindings"));
            let sig = super::super::rootsig::build(&[(Stage::Compute, &prog.bindings)], false).expect("rootsig from pack bindings");
            let rs: windows::Win32::Graphics::Direct3D12::ID3D12RootSignature =
                unsafe { gpu.device.CreateRootSignature(0, &sig.bytes) }.expect("CreateRootSignature");
            let mut desc = windows::Win32::Graphics::Direct3D12::D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::ManuallyDrop::new(Some(rs)),
                CS: windows::Win32::Graphics::Direct3D12::D3D12_SHADER_BYTECODE {
                    pShaderBytecode: ours.as_ptr().cast(),
                    BytecodeLength: ours.len(),
                },
                ..Default::default()
            };
            let pso = unsafe {
                gpu.device.CreateComputePipelineState::<windows::Win32::Graphics::Direct3D12::ID3D12PipelineState>(&desc)
            };
            unsafe { std::mem::ManuallyDrop::drop(&mut desc.pRootSignature) };
            pso.unwrap_or_else(|e| panic!("CreateComputePipelineState failed for {hash:016x}: {e}"));
            println!(
                "Verified live GTX_FAST_GI {hash:016x}: pack={}B -> ours={}B, PSO compiled with 0 errors",
                prog.code.len(),
                ours.len()
            );
        }
        assert!(gpu.complaints().is_empty(), "D3D12 debug complaints: {:?}", gpu.complaints());
    }

    #[test]
    fn one_that_binds_anything_else_stays() {
        let (hash, forms) = RENEWED[0];
        let mut other = forms[0].to_vec();
        let part = other.windows(4).position(|w| w == b"PSV0").unwrap() + 8;
        let list = part + 4 + u32::from_le_bytes(other[part..part + 4].try_into().unwrap()) as usize;
        other[list + 8 + 8] ^= 1;
        assert!(of(hash, Stage::Compute, &other).is_none());
        assert!(of(hash, Stage::Compute, b"no container").is_none());
        assert!(of(hash ^ 1, Stage::Compute, forms[0]).is_none());
        for n in 0..forms[0].len().min(4096) {
            let _ = declared(&forms[0][..n]);
        }
    }

    /// The pack of this PC has every one of them in a form there is a newer one for.
    #[test]
    #[ignore = "needs the pack of the game's programs"]
    fn every_one_has_its_place_in_the_real_pack() {
        let pack = super::super::pack::Pack::open(&super::super::pack::tests::real()).unwrap();
        for &(hash, forms) in all(false, true) {
            let program = pack.program(hash, Stage::Compute).unwrap();
            assert!(forms.iter().any(|f| **f == program.code[..]), "{hash:016x}");
        }
    }
}
