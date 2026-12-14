//! The disc of the galaxy, seen from outside before its renderer exists: one image of two panels.
//!
//! Left: the 2¹⁸ brightest stars of a galaxy of 10¹¹, as additive point splats only.
//! Right: the same stars over a smooth layer, the light of the stars that are not drawn,
//! whose surface brightness follows the same density model. Same camera, same exposure.
//! The question is the one of ADR 0033: can drawn stars alone give "a band of light"?
//!
//! The model is crude on purpose: an exponential disc with four logarithmic arms and a bar,
//! a power law of luminosity, colours of black bodies. Each draw comes from Philox4x32-10
//! (Salmon and others, 2011, https://doi.org/10.1145/2063384.2063405), keyed by the seed and
//! counted by the star, so the image is the same on every run.
//! The image is a PNG written by hand: zlib (RFC 1950) around stored deflate blocks (RFC 1951),
//! in the chunks of the PNG specification (W3C, https://www.w3.org/TR/png-3/).
//! Usage: `disc <path of the image>`.

use std::f64::consts::{PI, TAU};
use std::io;
use std::thread;
use std::time::Instant;

const STARS: u32 = 1 << 18;
const SEED: u32 = 20_261_214;

/// The stars of the galaxy that the drawn stars and the smooth layer stand for: the Milky Way
/// holds of the order of 10¹¹ stars for a stellar mass of about 5 × 10¹⁰ solar masses
/// (Bland-Hawthorn and Gerhard 2016, ARA&A 54, 529).
const GALAXY_STARS: f64 = 1e11;

// The disc, in kpc: an exponential surface density of scale length 2.6 kpc, truncated near
// 15 kpc, and a thin disc of scale height 0.3 kpc (Bland-Hawthorn and Gerhard 2016, §5 and §6).
const SCALE_LENGTH: f64 = 2.6;
const TRUNCATION: f64 = 15.0;
const SCALE_HEIGHT: f64 = 0.3;

// The bulge and bar: about 15 % of the stars in a triaxial Gaussian of 0.4 to 1 kpc, whose long
// axis lies about 27° from the line of sight of the Sun (Bland-Hawthorn and Gerhard 2016, §4).
// The camera looks from the azimuth of the Sun.
const BULGE_FRACTION: f64 = 0.15;
const BULGE_SCALES: [f64; 3] = [1.0, 0.5, 0.4];
const BAR_ANGLE: f64 = 27.0 * PI / 180.0;

// Four logarithmic arms of pitch angle 12°: Vallée 2017 (Astronomical Review 13, 113) fits the
// Milky Way with four arms of pitch about 12° to 13°. The arms modulate the density by
// 1 + 0.3 cos ψ, a crest-to-trough contrast of 1.9, of the order of the near-infrared amplitudes
// of the old discs of spirals (Grosbøl, Patsis and Pompei 2004, A&A 423, 849): a modulation,
// not lines. The radius where the arm of phase zero crosses the azimuth zero is arbitrary.
const ARMS: f64 = 4.0;
const PITCH: f64 = 12.0 * PI / 180.0;
const ARM_AMPLITUDE: f64 = 0.3;
const ARM_RADIUS: f64 = 1.0;

// The luminosity, in solar luminosities: dN/dL ∝ L⁻² from 0.01 to 10⁶, an assumption chosen
// steep, so that most stars are faint and few are bright. With 10¹¹ stars it sums to
// 1.8 × 10¹⁰ solar luminosities, the order of the luminosity of the Milky Way.
const LUMINOSITY_MIN: f64 = 0.01;
const LUMINOSITY_MAX: f64 = 1e6;

// Temperatures in kelvin, drawn log-uniform. Young stars, blue, mark the arms, as the OB stars
// first traced them (Morgan, Sharpless and Osterbrock 1952, AJ 57, 3); the old disc and the
// bulge are yellow and red. A disc star is young with probability ((1 + cos ψ) / 2)⁴, an
// assumption that keeps the young stars near the crests.
const YOUNG: (f64, f64) = (10_000.0, 30_000.0);
const OLD_DISC: (f64, f64) = (3_500.0, 5_500.0);
const OLD_BULGE: (f64, f64) = (3_500.0, 5_000.0);
const YOUNG_SHARPNESS: i32 = 4;
// The smooth layer is the light of faint stars: one colour for the disc, one for the bulge.
const SMOOTH_DISC_TEMPERATURE: f64 = 5_500.0;
const SMOOTH_BULGE_TEMPERATURE: f64 = 4_500.0;

// The camera: 50 kpc from the centre, 30° from face-on, a vertical field of 40° that frames the
// disc of 15 kpc with a margin, two square panels of 800 pixels.
const DISTANCE: f64 = 50.0;
const INCLINATION: f64 = 30.0 * PI / 180.0;
const FIELD_OF_VIEW: f64 = 40.0 * PI / 180.0;
const PANEL: usize = 800;

// The smooth layer is integrated along the ray of each pixel through the slab |z| ≤ 3 kpc, ten
// scale heights, in 256 steps of the midpoint rule: about 0.027 kpc each, 0.023 kpc in z.
const SLAB: f64 = 3.0;
const STEPS: usize = 256;

/// The key of the global operator of Reinhard and others, 2002, "Photographic tone reproduction
/// for digital images", ACM Transactions on Graphics 21 (3), 267: the log-average luminance maps
/// to 0.18.
const KEY: f64 = 0.18;

/// Philox4x32-10, with its multipliers and its Weyl constants, as in
/// 2026-12-13-generating-a-star-against-reading-it.
fn philox(counter: &mut [u32; 4], mut key0: u32, mut key1: u32) {
    for _ in 0..10 {
        let product0 = u64::from(0xD251_1F53_u32) * u64::from(counter[0]);
        let product1 = u64::from(0xCD9E_8D57_u32) * u64::from(counter[2]);
        let next = [
            (product1 >> 32) as u32 ^ counter[1] ^ key0,
            product1 as u32,
            (product0 >> 32) as u32 ^ counter[3] ^ key1,
            product0 as u32,
        ];
        *counter = next;
        key0 = key0.wrapping_add(0x9E37_79B9);
        key1 = key1.wrapping_add(0xBB67_AE85);
    }
}

/// The draws of one star: the counter is (star, round, 0, 0), as many rounds as rejection needs.
struct Stream {
    star: u32,
    round: u32,
    block: [u32; 4],
    used: usize,
}

impl Stream {
    fn new(star: u32) -> Self {
        Self {
            star,
            round: 0,
            block: [0; 4],
            used: 4,
        }
    }

    fn draw(&mut self) -> u32 {
        if self.used == 4 {
            self.block = [self.star, self.round, 0, 0];
            philox(&mut self.block, SEED, 0);
            self.round += 1;
            self.used = 0;
        }
        self.used += 1;
        self.block[self.used - 1]
    }

    /// A binary64 in (0, 1], so that its logarithm is finite.
    fn unit(&mut self) -> f64 {
        (f64::from(self.draw()) + 1.0) * (1.0 / 4_294_967_296.0)
    }

    fn log_uniform(&mut self, (low, high): (f64, f64)) -> f64 {
        low * (high / low).powf(self.unit())
    }

    /// Two independent standard normal draws, by the transform of Box and Muller (1958).
    fn gaussians(&mut self) -> (f64, f64) {
        let radius = (-2.0 * self.unit().ln()).sqrt();
        let angle = TAU * self.unit();
        (radius * angle.cos(), radius * angle.sin())
    }
}

/// cos ψ, where ψ is the phase of a point among the four arms: a logarithmic spiral
/// R = R₀ e^(φ tan p) has φ = ln(R / R₀) / tan p.
fn arm_cosine(radius: f64, azimuth: f64) -> f64 {
    let along = (radius.max(1e-9) / ARM_RADIUS).ln() / PITCH.tan();
    (ARMS * (azimuth - along)).cos()
}

/// The luminosity above which a star is drawn: N(> L) / N = 2¹⁸ / 10¹¹ for dN/dL ∝ L⁻².
fn luminosity_cut() -> f64 {
    let fraction = f64::from(STARS) / GALAXY_STARS;
    1.0 / (1.0 / LUMINOSITY_MAX + fraction * (1.0 / LUMINOSITY_MIN - 1.0 / LUMINOSITY_MAX))
}

/// The luminosity of the stars of the galaxy between two bounds, for dN/dL ∝ L⁻².
fn luminosity_between(low: f64, high: f64) -> f64 {
    let normalisation = 1.0 / (1.0 / LUMINOSITY_MIN - 1.0 / LUMINOSITY_MAX);
    GALAXY_STARS * normalisation * (high / low).ln()
}

struct Star {
    position: [f64; 3],
    luminosity: f64,
    temperature: f64,
}

fn rotate_bar([x, y, z]: [f64; 3], angle: f64) -> [f64; 3] {
    let (sin, cos) = angle.sin_cos();
    [cos * x - sin * y, sin * x + cos * y, z]
}

/// The angle of the long axis of the bar from the x axis: the camera lies towards −y, so the
/// line of sight in the plane is +y.
const BAR_ROTATION: f64 = PI / 2.0 - BAR_ANGLE;

/// One of the drawn stars, from its key alone.
fn star(key: u32, cut: f64) -> Star {
    let mut stream = Stream::new(key);
    // Inverse transform of dN/dL ∝ L⁻² on [cut, LUMINOSITY_MAX].
    let luminosity = 1.0 / (1.0 / cut - stream.unit() * (1.0 / cut - 1.0 / LUMINOSITY_MAX));
    if stream.unit() <= BULGE_FRACTION {
        let (a, b) = stream.gaussians();
        let (c, _) = stream.gaussians();
        let position = rotate_bar(
            [
                a * BULGE_SCALES[0],
                b * BULGE_SCALES[1],
                c * BULGE_SCALES[2],
            ],
            BAR_ROTATION,
        );
        return Star {
            position,
            luminosity,
            temperature: stream.log_uniform(OLD_BULGE),
        };
    }
    // R e^(−R / h) is a Gamma law of shape 2: the sum of two exponential draws.
    let radius = loop {
        let radius = -SCALE_LENGTH * (stream.unit() * stream.unit()).ln();
        if radius <= TRUNCATION {
            break radius;
        }
    };
    let (azimuth, cosine) = loop {
        let azimuth = TAU * stream.unit();
        let cosine = arm_cosine(radius, azimuth);
        if stream.unit() * (1.0 + ARM_AMPLITUDE) <= 1.0 + ARM_AMPLITUDE * cosine {
            break (azimuth, cosine);
        }
    };
    let height = SCALE_HEIGHT * stream.unit().ln();
    let height = if stream.draw() & 1 == 0 {
        height
    } else {
        -height
    };
    let young = ((1.0 + cosine) / 2.0).powi(YOUNG_SHARPNESS);
    let temperature = if stream.unit() <= young {
        stream.log_uniform(YOUNG)
    } else {
        stream.log_uniform(OLD_DISC)
    };
    Star {
        position: [radius * azimuth.cos(), radius * azimuth.sin(), height],
        luminosity,
        temperature,
    }
}

/// The density of the disc, normalised to one star, per kpc³.
fn disc_density([x, y, z]: [f64; 3]) -> f64 {
    let radius = x.hypot(y);
    if radius > TRUNCATION {
        return 0.0;
    }
    let ratio = TRUNCATION / SCALE_LENGTH;
    let surface = TAU * SCALE_LENGTH * SCALE_LENGTH * (1.0 - (1.0 + ratio) * (-ratio).exp());
    (-radius / SCALE_LENGTH).exp() / surface
        * (1.0 + ARM_AMPLITUDE * arm_cosine(radius, y.atan2(x)))
        * (-z.abs() / SCALE_HEIGHT).exp()
        / (2.0 * SCALE_HEIGHT)
}

/// The density of the bulge, normalised to one star, per kpc³.
fn bulge_density(position: [f64; 3]) -> f64 {
    let local = rotate_bar(position, -BAR_ROTATION);
    let mut exponent = 0.0;
    let mut volume = (TAU).powf(1.5);
    for k in 0..3 {
        let t = local[k] / BULGE_SCALES[k];
        exponent += t * t;
        volume *= BULGE_SCALES[k];
    }
    (-0.5 * exponent).exp() / volume
}

/// One lobe of the CIE 1931 colour matching functions as fitted by Wyman, Sloan and Shirley 2013,
/// "Simple analytic approximations to the CIE XYZ color matching functions", JCGT 2 (2), 1.
fn lobe(wavelength: f64, mean: f64, below: f64, above: f64) -> f64 {
    let t = (wavelength - mean) / if wavelength < mean { below } else { above };
    (-0.5 * t * t).exp()
}

/// The linear sRGB colour of a black body of luminance one: its spectrum (Planck), through the
/// colour matching functions, then the matrix of IEC 61966-2-1 from XYZ to linear sRGB.
/// An approximation: the luminosity of a star is taken as its luminance, with no bolometric
/// correction, and a negative channel is clipped to zero.
fn colour(temperature: f64) -> [f64; 3] {
    // The second radiation constant hc / k, in nm K (CODATA).
    const SECOND_RADIATION: f64 = 1.438_777e7;
    let mut xyz = [0.0; 3];
    for step in 0..=80 {
        let wavelength = 380.0 + 5.0 * f64::from(step);
        let radiance =
            wavelength.powi(-5) / ((SECOND_RADIATION / (wavelength * temperature)).exp() - 1.0);
        xyz[0] += radiance
            * (1.056 * lobe(wavelength, 599.8, 37.9, 31.0)
                + 0.362 * lobe(wavelength, 442.0, 16.0, 26.7)
                - 0.065 * lobe(wavelength, 501.1, 20.4, 26.2));
        xyz[1] += radiance
            * (0.821 * lobe(wavelength, 568.8, 46.9, 40.5)
                + 0.286 * lobe(wavelength, 530.9, 16.3, 31.1));
        xyz[2] += radiance
            * (1.217 * lobe(wavelength, 437.0, 11.8, 36.0)
                + 0.681 * lobe(wavelength, 459.0, 26.0, 13.8));
    }
    let [x, y, z] = xyz;
    let rgb = [
        (3.2406 * x - 1.5372 * y - 0.4986 * z).max(0.0),
        (-0.9689 * x + 1.8758 * y + 0.0415 * z).max(0.0),
        (0.0557 * x - 0.2040 * y + 1.0570 * z).max(0.0),
    ];
    let scale = 1.0 / luminance(rgb);
    rgb.map(|channel| channel * scale)
}

/// The luminance of linear sRGB (IEC 61966-2-1).
fn luminance([r, g, b]: [f64; 3]) -> f64 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// A pinhole camera that looks at the centre of the galaxy.
struct Camera {
    position: [f64; 3],
    forward: [f64; 3],
    right: [f64; 3],
    up: [f64; 3],
    /// The focal length, in pixels.
    focal: f64,
}

impl Camera {
    fn new() -> Self {
        let (sin, cos) = INCLINATION.sin_cos();
        Self {
            position: [0.0, -DISTANCE * sin, DISTANCE * cos],
            forward: [0.0, sin, -cos],
            right: [1.0, 0.0, 0.0],
            up: [0.0, cos, sin],
            focal: PANEL as f64 / 2.0 / (FIELD_OF_VIEW / 2.0).tan(),
        }
    }

    /// The point of the image, in pixels from the top left corner, and the squared distance.
    fn project(&self, point: [f64; 3]) -> Option<(f64, f64, f64)> {
        let relative = [0, 1, 2].map(|k| point[k] - self.position[k]);
        let depth = dot(relative, self.forward);
        (depth > 0.0).then(|| {
            let half = PANEL as f64 / 2.0;
            (
                half + self.focal * dot(relative, self.right) / depth,
                half - self.focal * dot(relative, self.up) / depth,
                dot(relative, relative),
            )
        })
    }

    /// The unit direction of the ray through the centre of a pixel, and its solid angle.
    fn ray(&self, column: usize, row: usize) -> ([f64; 3], f64) {
        let half = PANEL as f64 / 2.0;
        let a = column as f64 + 0.5 - half;
        let b = half - (row as f64 + 0.5);
        let direction =
            [0, 1, 2].map(|k| self.forward[k] * self.focal + self.right[k] * a + self.up[k] * b);
        let length = dot(direction, direction).sqrt();
        let cosine = self.focal / length;
        (
            direction.map(|component| component / length),
            cosine * cosine * cosine / (self.focal * self.focal),
        )
    }
}

/// Adds a flux to the four pixels around a point, in proportion to their overlap (bilinear), and
/// returns the flux that fell inside the panel.
fn splat(panel: &mut [[f64; 3]], x: f64, y: f64, flux: f64, rgb: [f64; 3]) -> f64 {
    let (left, top) = ((x - 0.5).floor(), (y - 0.5).floor());
    let (dx, dy) = (x - 0.5 - left, y - 0.5 - top);
    let mut inside = 0.0;
    for (column, row, weight) in [
        (left, top, (1.0 - dx) * (1.0 - dy)),
        (left + 1.0, top, dx * (1.0 - dy)),
        (left, top + 1.0, (1.0 - dx) * dy),
        (left + 1.0, top + 1.0, dx * dy),
    ] {
        if column < 0.0 || row < 0.0 || column >= PANEL as f64 || row >= PANEL as f64 {
            continue;
        }
        let pixel = &mut panel[row as usize * PANEL + column as usize];
        for k in 0..3 {
            pixel[k] += flux * weight * rgb[k];
        }
        inside += flux * weight;
    }
    inside
}

/// The flux of the smooth layer in each pixel: Ω / 4π ∫ j ds along its ray, where j is the
/// luminosity of the stars not drawn per kpc³. A volume s² Ω ds at distance s gives the flux
/// j s² Ω ds / (4π s²): the same unit as a star, L / (4π d²).
fn smooth_layer(camera: &Camera, light: f64) -> Vec<[f64; 3]> {
    let disc_colour = colour(SMOOTH_DISC_TEMPERATURE).map(|c| c * light * (1.0 - BULGE_FRACTION));
    let bulge_colour = colour(SMOOTH_BULGE_TEMPERATURE).map(|c| c * light * BULGE_FRACTION);
    let mut panel = vec![[0.0; 3]; PANEL * PANEL];
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let rows = PANEL.div_ceil(threads);
    thread::scope(|scope| {
        for (index, band) in panel.chunks_mut(rows * PANEL).enumerate() {
            let (disc_colour, bulge_colour) = (&disc_colour, &bulge_colour);
            scope.spawn(move || {
                for (offset, pixel) in band.iter_mut().enumerate() {
                    let (column, row) = (offset % PANEL, index * rows + offset / PANEL);
                    let (direction, solid_angle) = camera.ray(column, row);
                    let enter = (camera.position[2] - SLAB) / -direction[2];
                    let exit = (camera.position[2] + SLAB) / -direction[2];
                    let step = (exit - enter) / STEPS as f64;
                    let (mut disc, mut bulge) = (0.0, 0.0);
                    for i in 0..STEPS {
                        let s = enter + (i as f64 + 0.5) * step;
                        let point = [0, 1, 2].map(|k| camera.position[k] + s * direction[k]);
                        disc += disc_density(point);
                        bulge += bulge_density(point);
                    }
                    let factor = solid_angle / (4.0 * PI) * step;
                    for k in 0..3 {
                        pixel[k] = factor * (disc * disc_colour[k] + bulge * bulge_colour[k]);
                    }
                }
            });
        }
    });
    panel
}

/// The global operator of Reinhard and others 2002 on the luminance, the hue kept; a colour
/// brighter than white is scaled down to the gamut; then the transfer function of sRGB
/// (IEC 61966-2-1).
fn tone_map(rgb: [f64; 3], exposure: f64) -> [u8; 3] {
    let world = luminance(rgb);
    if world <= 0.0 {
        return [0; 3];
    }
    let scaled = world * exposure;
    let display = scaled / (1.0 + scaled);
    let mapped = rgb.map(|channel| channel * display / world);
    let peak = mapped.iter().copied().fold(1.0, f64::max);
    mapped.map(|channel| {
        let linear = channel / peak;
        let encoded = if linear <= 0.003_130_8 {
            12.92 * linear
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        };
        (encoded * 255.0).round() as u8
    })
}

/// CRC-32 of ISO 3309 and ITU-T V.42, as the PNG specification defines it (its Annex D).
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                0xEDB8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Adler-32 of RFC 1950, §8.2.
fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1_u32, 0_u32);
    for &byte in bytes {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = png.len();
    png.extend_from_slice(kind);
    png.extend_from_slice(data);
    let crc = crc32(&png[start..]);
    png.extend_from_slice(&crc.to_be_bytes());
}

/// A PNG of 8-bit RGB, without filters (type 0 on each line), in stored deflate blocks.
fn png(width: usize, height: usize, pixels: &[[u8; 3]]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(height * (1 + 3 * width));
    for line in pixels.chunks(width) {
        raw.push(0);
        raw.extend(line.iter().flatten());
    }
    // CMF 0x78: deflate with a window of 32 KiB; FLG 0x01 makes CMF × 256 + FLG a multiple of 31.
    let mut zlib = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65_535).collect();
    for (index, block) in blocks.iter().enumerate() {
        // BFINAL on the last block, BTYPE 00: stored. Then LEN and NLEN, little-endian.
        zlib.push(u8::from(index + 1 == blocks.len()));
        let length = block.len() as u16;
        zlib.extend_from_slice(&length.to_le_bytes());
        zlib.extend_from_slice(&(!length).to_le_bytes());
        zlib.extend_from_slice(block);
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&(width as u32).to_be_bytes());
    header.extend_from_slice(&(height as u32).to_be_bytes());
    // Bit depth 8, colour type 2 (truecolour), compression 0, filter 0, interlace 0.
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut png, b"IHDR", &header);
    chunk(&mut png, b"IDAT", &zlib);
    chunk(&mut png, b"IEND", &[]);
    png
}

fn main() -> io::Result<()> {
    let path = std::env::args()
        .nth(1)
        .ok_or_else(|| io::Error::other("usage: disc <path of the image>"))?;
    let start = Instant::now();
    let camera = Camera::new();
    let cut = luminosity_cut();
    let drawn_light = luminosity_between(cut, LUMINOSITY_MAX);
    let smooth_light = luminosity_between(LUMINOSITY_MIN, cut);

    let mut stars = vec![[0.0; 3]; PANEL * PANEL];
    let mut star_flux = 0.0;
    for key in 0..STARS {
        let star = star(key, cut);
        if let Some((x, y, squared_distance)) = camera.project(star.position) {
            let flux = star.luminosity / (4.0 * PI * squared_distance);
            star_flux += splat(&mut stars, x, y, flux, colour(star.temperature));
        }
    }

    let smooth = smooth_layer(&camera, smooth_light);
    let smooth_flux: f64 = smooth.iter().copied().map(luminance).sum();
    let both: Vec<[f64; 3]> = stars
        .iter()
        .zip(&smooth)
        .map(|(a, b)| [a[0] + b[0], a[1] + b[1], a[2] + b[2]])
        .collect();

    // One exposure for both panels: the log-average luminance of the right panel over the
    // pixels whose ray meets the plane of the disc within its truncation (Reinhard and others
    // 2002, equation 1), mapped to the key.
    let (mut log_sum, mut count) = (0.0, 0_u32);
    for row in 0..PANEL {
        for column in 0..PANEL {
            let (direction, _) = camera.ray(column, row);
            let s = camera.position[2] / -direction[2];
            let (x, y) = (
                camera.position[0] + s * direction[0],
                camera.position[1] + s * direction[1],
            );
            let value = luminance(both[row * PANEL + column]);
            if x.hypot(y) <= TRUNCATION && value > 0.0 {
                log_sum += value.ln();
                count += 1;
            }
        }
    }
    let log_average = (log_sum / f64::from(count)).exp();
    let exposure = KEY / log_average;

    let mut image = Vec::with_capacity(2 * PANEL * PANEL);
    for row in 0..PANEL {
        for panel in [&stars, &both] {
            image.extend(
                panel[row * PANEL..(row + 1) * PANEL]
                    .iter()
                    .map(|&rgb| tone_map(rgb, exposure)),
            );
        }
    }
    // The image is too large to keep in the repository: the CRC-32 of its file, in the raw
    // output, tells whether a run gives back the image that the logbook judged.
    let file = png(2 * PANEL, PANEL, &image);
    let file_crc = crc32(&file);
    std::fs::write(&path, file)?;
    let elapsed = start.elapsed().as_secs_f64();

    println!(
        "stars: {STARS}, the brightest of {GALAXY_STARS:e}: luminosity from {cut:.0} to {LUMINOSITY_MAX:e} L_sun"
    );
    println!("seed: {SEED} (key of Philox4x32-10)");
    println!(
        "camera: {DISTANCE} kpc from the centre, {:.0}° from face-on, field of view {:.0}°, two panels of {PANEL} × {PANEL} pixels",
        INCLINATION.to_degrees(),
        FIELD_OF_VIEW.to_degrees()
    );
    println!(
        "exposure: {exposure:.4e} per L_sun kpc⁻², key {KEY} over a log-average luminance of {log_average:.4e} L_sun kpc⁻² in {count} pixels"
    );
    println!("total flux, left panel (stars): {star_flux:.6e} L_sun kpc⁻²");
    println!(
        "total flux, right panel (stars and smooth layer): {:.6e} L_sun kpc⁻²",
        star_flux + smooth_flux
    );
    println!(
        "fraction of the right panel's light from the smooth layer: {:.4} (expected from the luminosities, {:.4})",
        smooth_flux / (star_flux + smooth_flux),
        smooth_light / (smooth_light + drawn_light)
    );
    println!("run time: {elapsed:.2} s");
    // The path is left out, so that the raw output does not depend on the machine.
    println!("image: CRC-32 of the file {file_crc:08x}");
    Ok(())
}
