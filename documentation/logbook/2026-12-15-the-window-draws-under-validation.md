---
date: 2026-12-15
kind: measurement
---

# The window draws under validation

On Windows, with the Khronos validation layer
and its validation of synchronisation turned on,
the interactive window drew `two-body-eccentric`
through a minimise, a restore, a hide, a show and two resizes
without one message of validation,
and closed with the exit code 0.
The presentation went by the fallback, without fences of presentation:
the path of `VK_EXT_swapchain_maintenance1`
did not run in this window and stays unverified there.

## Question

Does the window of INCREMENT-2 draw the planet, its star and the trail
without a message of the validation layers,
synchronisation included,
when a player minimises, restores, hides and resizes it,
and which path of presentation does it take?

## Conditions

| Field | Value |
| --- | --- |
| Commit | c19ef5a |
| Configuration | The configurator `interactive`, built with `cargo build --target x86_64-pc-windows-gnu -p configurator-interactive` in the development shell, debug assertions on, which turns on the validation layers that the loader finds; run natively on Windows; the loader asked to list the layers that it inserts (`VK_LOADER_DEBUG=layer`) |
| Fixture | `two-body-eccentric`, which the configurator starts, at one day per second |
| Seeds | The seed 137 of the fixture |
| Units | Pixels of the window; days and revisions of the title; messages of validation |
| Numerical settings | The script `drive-the-window.ps1` waits 3 s, then minimises, restores, hides, shows, resizes to 1 280 × 800 and to 420 × 300 pixels, each step followed by 2 s, or 3 s after the hide, records the title and a picture after each step, then closes the window |
| Repetitions | One run, the one recorded, after three runs that settled the script |
| Date | 2026-12-15 |
| Machine | AMD Ryzen 9 9900X; AMD Radeon RX 9070 XT, driver 32.0.31044.16; Windows 11, build 26200; Vulkan SDK 1.4.363.1 |

## Result

| Step | Size, pixels | Revision in the title |
| --- | --- | --- |
| Shown | 816 × 639 | 121 |
| Minimised | 160 × 28 | 211 |
| Restored | 816 × 639 | 299 |
| Hidden | 816 × 639 | 430 |
| Shown again | 816 × 639 | 518 |
| Larger | 1 280 × 800 | 609 |
| Smaller | 420 × 300 | 700 |

- The loader inserted `VK_LAYER_KHRONOS_validation`,
  and the program wrote that it drew under the validation layers,
  synchronisation included.
- No message of validation reached the standard error.
- The program wrote that it drew on the Radeon RX 9070 XT
  in `R8G8B8A8_SRGB`, without fences of presentation:
  the fallback ran, `VK_EXT_swapchain_maintenance1` did not.
  The tests on lavapipe draw through both paths,
  through a headless surface, not this window.
- The revision kept rising while the window was minimised or hidden,
  so a hidden window did not block the loop.
- The pictures after the restore, the show and both resizes
  showed the star and the planet as discs, in yellow and blue,
  not washed out, and the trail as a line,
  each within the window; none was black.
- The window closed with the exit code 0.
- The loader also inserted two implicit layers of the machine,
  the hook of OBS and the switchable graphics of AMD.
- The window was not run under WSLg:
  its first run there, before the fixes of the renderer,
  stopped the compositor of WSLg.

## Consequences

- The criteria of INCREMENT-1 and INCREMENT-2 pass on c19ef5a,
  so INCREMENT-2 meets its definition of done (VERDICT-5).
- The path of `VK_EXT_swapchain_maintenance1`
  stays unverified in a window until a run takes it.

## Evidence

The program is the script
[`drive-the-window.ps1`](evidence/2026-12-15-the-window-draws-under-validation/drive-the-window.ps1),
run from PowerShell on Windows
on a copy of the debug build of commit c19ef5a.
Its pictures stay on the machine that ran it.

| Program | Raw output |
| --- | --- |
| `pwsh -NoProfile -ExecutionPolicy Bypass -File drive-the-window.ps1 -Executable configurator-interactive.exe -Pictures <folder>` | [`window.txt`](evidence/2026-12-15-the-window-draws-under-validation/window.txt) |
