---
date: 2026-12-14
kind: measurement
---

# The disc before its renderer

A crude disc of 10¹¹ stars, seen from 50 kpc,
reads as a spiral galaxy when its 2¹⁸ brightest stars are drawn alone,
but those stars give no band of light beyond about 10 kpc:
there they scatter as points on black.
A smooth layer of the light of the stars not drawn
fills the disc and carries 69.9 % of the light of the image.
The integrated light of the unresolved members that LIGHT-1 requires
is thus what makes the band of light of the
[vision](../explanation/vision.md),
and not a refinement of it.

## Question

Can stars drawn from their keys alone,
as [ADR 0033](../decisions/0033-draw-the-galaxy-on-the-graphics-card-from-member-keys.md)
draws them,
give the band of light that the vision promises
from across a galaxy,
or does the view need a smooth layer of unresolved light?

## Conditions

| Field | Value |
| --- | --- |
| Commit | 9ac087e |
| Configuration | The program `disc` of the workspace of the measurements, built with `--release`; its pixels computed in bands of rows on 6 threads, each pixel by one thread |
| Fixture | A galaxy of 10¹¹ stars: an exponential disc of scale length 2.6 kpc and scale height 0.3 kpc, cut at 15 kpc; a bar of 15 % of the stars; four logarithmic arms of pitch 12° that modulate the density by 1 + 0.3 cos ψ; luminosities from 0.01 to 10⁶ solar luminosities in a power law of exponent −2; colours of black bodies, the young stars on the crests of the arms. Its 2¹⁸ brightest stars, from 3 800 solar luminosities, are drawn one by one; the light of the others forms the smooth layer |
| Seeds | 20 261 214, the key of Philox4x32-10; the stars are counted 0 to 2¹⁸ − 1 |
| Units | Solar luminosities per kpc² for fluxes; kpc; degrees |
| Numerical settings | A camera at 50 kpc from the centre, 30° from face-on, with a field of view of 40°; two panels of 800 × 800 pixels; additive splats of flux in 1/d²; the smooth layer integrated along each ray over \|z\| ≤ 3 kpc in 256 steps; one exposure for both panels, from the log-average luminance of the right panel within the disc, with the tone map of [Reinhard and others, 2002](https://doi.org/10.1145/566654.566575), at a key of 0.18, then the encoding of sRGB |
| Repetitions | Two runs, which gave the same file, of CRC-32 d6f91daf |
| Date | 2026-12-14 |
| Machine | AMD Ryzen 9 9900X, WSL2 with 6 virtual processors; rustc 1.102.0-nightly of 2026-12-04 |

## Result

| Observable | Value |
| --- | --- |
| Stars drawn | 262 144, from 3 800 to 10⁶ solar luminosities |
| Total flux of the stars alone | 1.751 × 10⁵ L☉ kpc⁻² |
| Total flux of the stars and the smooth layer | 5.816 × 10⁵ L☉ kpc⁻² |
| Part of the smooth layer in that flux | 0.6989, against 0.6975 expected from the luminosities |
| Exposure | 0.3769 per L☉ kpc⁻², over 305 990 pixels of the disc |
| Time of a run | 1.7 s |

The author and the agent looked at the image.
The judgement is by eye, on a crude render,
so it can refute a design and cannot confirm one.

| Panel | What it shows |
| --- | --- |
| Stars alone | A grainy spiral: four bluish arms and a pale orange bulge read clearly inside about 10 kpc; beyond, the stars thin out into scattered points on black, with no band of light |
| Stars and smooth layer | A bright, continuous disc, with the arms as gentle waves of light and stars over them; at this exposure the arms fade into the disc, and the cut at 15 kpc shows as a sharp elliptical edge, an artefact of the model |

## Consequences

- LIGHT-1 and LIGHT-2 carry the band of light:
  drawn stars alone leave the outer disc as scattered points,
  so the view draws the integrated light of the unresolved members
  with the stars from their keys of ADR 0033.
- INCREMENT-3 shows the whole disc,
  while CRITERION-GALAXY-18, the first criterion that checks LIGHT-1,
  waits for INCREMENT-4.
  The roadmap is unchanged:
  whether INCREMENT-3 should draw and check the integrated light
  is a choice for the author.
- A generated disc tapers its density at its edge:
  a hard cut shows in the integrated light.
- The next look flies in from this view to one star,
  to see where the band resolves into stars without popping.

## Evidence

The program and its raw output are in
[`evidence/2026-12-14-the-disc-before-its-renderer/`](evidence/2026-12-14-the-disc-before-its-renderer).
The image is not kept, since it is too large for the repository:
the guide
[Run the measurements of the logbook again](../how-to-guides/run-the-measurements-of-the-logbook-again.md)
renders it again, and its CRC-32 in the raw output
tells whether it is the image that this entry judged.

| Program | Raw output |
| --- | --- |
| [`disc.rs`](evidence/2026-12-14-the-disc-before-its-renderer/src/bin/disc.rs) | [`disc.txt`](evidence/2026-12-14-the-disc-before-its-renderer/disc.txt) |
