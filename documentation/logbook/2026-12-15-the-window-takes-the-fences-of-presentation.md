---
date: 2026-12-15
kind: measurement
---

# The window takes the fences of presentation

On Windows, the AMD driver offers `swapchain_maintenance1`
and `surface_maintenance1` under their KHR names only,
which is why the window took the fallback in
[the run before](2026-12-15-the-window-draws-under-validation.md):
neither the driver nor an implicit layer took the EXT names away,
the driver never offered them.
Once the renderer took the KHR names,
the window drew with fences of presentation
through a minimise, a restore, a hide, a show and two resizes,
under the validation layer and its validation of synchronisation,
without one message of validation,
with the implicit layers of the machine and without them,
and closed with the exit code 0 both times.

## Question

Does the AMD driver, or an implicit layer of the machine,
take `VK_EXT_swapchain_maintenance1` away from the window,
and does the window draw without a message of validation
once it presents with fences?

## Conditions

| Field | Value |
| --- | --- |
| Commit | 7865e19 |
| Configuration | The configurator `interactive`, built with `cargo build --target x86_64-pc-windows-gnu -p configurator-interactive` in the development shell, debug assertions on, which turns on the validation layers that the loader finds; run natively on Windows; the loader asked to list the layers that it inserts (`VK_LOADER_DEBUG=layer`); a second run with the implicit layers turned off (`VK_LOADER_LAYERS_DISABLE=~implicit~`) |
| Fixture | `two-body-eccentric`, which the configurator starts, at one day per second |
| Seeds | The seed 137 of the fixture |
| Units | Pixels of the window; days and revisions of the title; messages of validation |
| Numerical settings | The script `drive-the-window.ps1` waits 3 s, then minimises, restores, hides, shows, resizes to 1 280 × 800 and to 420 × 300 pixels, each step followed by 2 s, or 3 s after the hide, records the title and a picture after each step, then closes the window |
| Repetitions | One run with the implicit layers and one without, the ones recorded, after one run without them that drove a helper window of winit instead of the window, which the script now skips |
| Date | 2026-12-15 |
| Machine | AMD Ryzen 9 9900X; AMD Radeon RX 9070 XT, driver 32.0.31044.16; Windows 11, build 26200; Vulkan SDK 1.4.363.1 |

## Result

| Step | Size, pixels | Revision, implicit layers on | Revision, implicit layers off |
| --- | --- | --- | --- |
| Shown | 816 × 639 | 125 | 125 |
| Minimised | 160 × 28 | 215 | 215 |
| Restored | 816 × 639 | 303 | 304 |
| Hidden | 816 × 639 | 433 | 434 |
| Shown again | 816 × 639 | 522 | 522 |
| Larger | 1 280 × 800 | 613 | 613 |
| Smaller | 420 × 300 | 704 | 704 |

- The `vulkaninfo` of the SDK lists `VK_KHR_get_surface_capabilities2`
  and `VK_KHR_surface_maintenance1` among the extensions of the instance,
  `VK_KHR_swapchain_maintenance1` among those of the device,
  with the feature `swapchainMaintenance1` true,
  and no extension named `VK_EXT_swapchain_maintenance1`
  or `VK_EXT_surface_maintenance1`.
- With its implicit layers, the loader inserted `VK_LAYER_KHRONOS_validation`,
  the hook of OBS and the switchable graphics of AMD;
  without them, `VK_LAYER_KHRONOS_validation` alone.
- In both runs, the program wrote that it drew under the validation layers,
  synchronisation included,
  and on the Radeon RX 9070 XT in `R8G8B8A8_SRGB`
  with fences of presentation, by `VK_KHR_swapchain_maintenance1`.
- No message of validation reached the standard error in either run.
- The revision kept rising while the window was minimised or hidden.
- The pictures after the restore, the show and both resizes
  showed the star and the planet as discs, in yellow and blue,
  and the trail as a line, each within the window; none was black.
- The window closed with the exit code 0 in both runs.

## Consequences

- The path with fences of presentation is verified in a window,
  and the fallback in the run before:
  both paths of presentation have run on this machine.
- BACKLOG-55 is answered and leaves the backlog.

## Evidence

The program is the script
[`drive-the-window.ps1`](evidence/2026-12-15-the-window-takes-the-fences-of-presentation/drive-the-window.ps1),
run from PowerShell on Windows
on a copy of the debug build of commit 7865e19.
Its pictures stay on the machine that ran it.

| Program | Raw output |
| --- | --- |
| `pwsh -NoProfile -ExecutionPolicy Bypass -File drive-the-window.ps1 -Executable configurator-interactive.exe -Pictures <folder>` | [`window.txt`](evidence/2026-12-15-the-window-takes-the-fences-of-presentation/window.txt) |
| The same, after `$env:VK_LOADER_LAYERS_DISABLE = '~implicit~'` | [`window-without-the-implicit-layers.txt`](evidence/2026-12-15-the-window-takes-the-fences-of-presentation/window-without-the-implicit-layers.txt) |
| `vulkaninfoSDK.exe \| Select-String -Pattern 'surface_maintenance1\|swapchain_maintenance1\|get_surface_capabilities2\|swapchainMaintenance1'` | [`vulkaninfo.txt`](evidence/2026-12-15-the-window-takes-the-fences-of-presentation/vulkaninfo.txt) |
