# Task: Fix GTX 16xx (no rays) lighting in covered and transition areas

## Status

Implemented on branch `freebuff/47516f33f9544b2f3ff82a54` (commit `b9f2a70`):
- Aura 2.0.0 estimate ported to `estimate.rs` / `estimate.hlsl` (new DXIL: `remember`, `surround`, `view`, `answer`).
- `Role::Probes` (`b48d48f8304e5bd3`) and `Role::ResolvesFurther` added; `raise` is skipped when probes were answered.
- No-ray resolve: `34fb51b8a0312e82.creases` selected on `!traces` cards unless `CLANCY_GTX_FAST_GI=1`.
- `Light::Probes` added; default is 1 (on).
- CI check: `.github/workflows/gtx-lighting-check.yml` (Windows runner: `cargo check --tests` and `renewed::tests`). Run 52829797241 passed: type check and tests succeeded.
- Not yet verified in game on a GTX 1660 Ti.

## Problem

On a GTX 1660 Ti 6 GB the game runs with ray tracing off (the card has DXR 1.0 only).
Open outdoor areas look fine. A fully closed room looks fine. But a roof with openings,
a window with blinds, and cinematic shots look wrong:

- ceiling under the roof goes black,
- the bright opening and the floor wash out or clip,
- a face can smear/ghost when the camera cuts.

Setting `CLANCY_GTX_FAST_GI=0` or leaving it unset does not change this.

## What was checked

- Clancy base is upstream Clancy 3.1.1 (`51cb3ed`); the GTX work added the launcher,
  VRAM limits, VRS and the fast GI shaders (`e2320fb`, `cb49573`).
- Aura v2.0.0 (`nogueiraaaabb/aura`, branch `aura-2.0.0`, commit `8a34c23`) is a
  newer fork of the same engine (Darner/larp). Its no-ray lighting is more complete.
- Aura was cloned to `/tmp/aura-study` only for this study and then deleted.

## Root cause

There are two separate gaps. The first was patched (fast GI is now opt-in), but the
second remains and explains why the bug stayed after `CLANCY_GTX_FAST_GI=0`.

### 1. Fast GI shaders zero diffuse GI (Clancy only)

`native/crates/clancy-native-pc/shaders/programs/*.nort.compute.hlsl`:
`34fb51b8a0312e82.nort`, `2dc364df5d3278b8.nort` and `940c2635dc1312f4.nort`
skip sky, ambient, SH and diffuse history and write zero diffuse GI. They assume the
estimate replaces it. Aura never does this: it runs the full engine GI programs.

Status: `gtx_fast_gi()` in `native/crates/clancy-native-pc/src/render/renewed.rs` is
now off unless `CLANCY_GTX_FAST_GI=1`. This alone did not fix the symptom.

### 2. Clancy has an older no-ray estimator than Aura (main remaining gap)

On a no-ray card the engine's own probe rays find no scene light. The estimator is
what supplies light for them. Compare:

| Part | Clancy now | Aura 2.0.0 |
| --- | --- | --- |
| `estimate.rs` roles | 14 roles; no `Role::Probes`, no `ResolvesFurther` | 15 roles, adds `Role::Probes` (`b48d48f8304e5bd3`) and `ResolvesFurther` (`cf76...`, `3b4f...`) |
| `estimate.rs` passes | `keep`, `mean`, `place`, `gather`, `gather_more`, `clear_air`, `reflect_light`, `bound_light`, `raise`, ... | adds `view`, `remember`, `surround`, `answer` (probe rays get the light seen along each direction, 32x32 directions) |
| Camera constants | not read | reads camera from engine root constants (`CAMERA`, `CAMERA_OF_MISSES`, `CAMERA_OF_PROBES`) |
| When probes are answered | never | `raise` is skipped that frame, so the engine's own surface GI stays |
| Resolve for no-ray cards | pack's resolve or `.nort` zeroing resolve | `34fb51b8a0312e82` built with `-DDARNER_CREASES`: adds `light_creases.hlsli` contact shade and `light_follows` history clamp |
| Optional steady GI | none | `gi_steady.hlsli` (`steady_light`, off by default) |
| Far RT shadow passes | `CLANCY_GTX_SKIP_DEAD_RT` default on: skips `DISTANT` passes | no such skip; only `GLASS` is left out with rays off |

Aura docs (`native/docs/PC_RENDER.md`, "Light without rays") say the engine's own
probes work without rays once their rays are answered with what was seen, and that
the estimator only fills light where a probe's ray found nothing. Clancy instead
always overlays its coarse 64x36 cell light through `raise`. That is the flat light
and wrong shadow/bounce split at the sun/shade boundary.

Aura also found two visible no-ray faults that Clancy does not handle:
- no contact shading without rays, so creases stay flat;
- old light stays on surfaces when the view turns, which leaves an outline of people
  and objects (and the lag seen in cinematic cuts).

Files in Aura to port from:
- `native/crates/darner-pc/src/render/estimate.rs`
- `native/crates/darner-pc/shaders/estimate.hlsl`
- `native/crates/darner-pc/src/render/renewed.rs` (`CREASES`, `NO_RAYS`, `of`)
- `shaders/replace/light_creases.hlsli`
- `shaders/replace/34fb51b8a0312e82.compute.hlsl` (`DARNER_CREASES` blocks)
- optional: `shaders/replace/gi_steady.hlsli`, `shaders/replace/light_nearby.hlsli`

## Task plan

1. Keep the fast `.nort` GI shaders opt-in (done). Never enable them by default.
2. Port the newer estimator to `native/crates/clancy-native-pc`:
   - add `Role::Probes` and `Role::ResolvesFurther` to `ROLES`,
   - add `view`, `remember`, `surround`, `answer` to `shaders/estimate.hlsl` and their DXIL,
   - add camera extraction and `answer_rays`; make `Resolves`/`ResolvesFurther` keep the
     engine's light when probes were answered this frame,
   - enlarge the cells buffer as Aura does (`CELL_BYTES` adds 5 + 4x32x32 float4s).
3. Replace the no-ray resolve: build the `-DDARNER_CREASES` form of
   `34fb51b8a0312e82` and use it on `!traces` cards instead of the `.nort` version.
   Keep the full `2dc364df5d3278b8` and `940c2635dc1312f4` programs.
4. Do not skip `DISTANT` passes by default, or keep `CLANCY_GTX_SKIP_DEAD_RT` only
   as a manual option (Aura keeps them; check frame cost on 6 GB first).
5. Rebuild DXIL with `dxc` (`cs_6_6`, `-DCLANCY_PACK_TABLES` for the tabled forms).
   `dxc` is not available in this Linux workspace, so this needs a Windows build step.
6. Test on GTX 1660 Ti 6 GB: roof with openings, window with blinds, outdoor sun,
   closed room, night, cinematic camera. Watch VRAM (limit 6 GB) and frame time.
   The estimator passes are full-screen; the extra buffer is only about 66 KB, but
   the per-frame cost is not measured yet.

## Notes

- Aura is GPL-3.0-or-later, same family as this project. Keep attribution in the
  shader headers and `NOTICE.md` when porting code.
- The earlier README/launcher text change (fast GI opt-in) stays valid. It must be
  rebuilt to take effect; a log without `CLANCY_GTX_FAST_GI=1 is using the fast GI
  shaders` means the `.nort` shaders are not running.
