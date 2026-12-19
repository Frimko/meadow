use super::{
    random::Random,
    utils::{point, vertex},
};
use crate::types::{Blade, Vertex};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

#[derive(Default)]
pub struct Landscape {
    pub mesh: Vec<Vertex>,
    pub blades: Vec<Blade>,
}

impl Landscape {
    pub fn new() -> Self {
        let mut scene = Self::default();
        let mut rng = Random(934821);
        scene.ground();
        scene.ridges(&mut rng);
        // A wind-shaped tree on the right, with a much smaller group on the opposite slope.
        scene.tree(&mut rng, point(10.2, 18.5), 4.7);
        scene.tree(&mut rng, point(-17.0, 27.5), 2.5);
        scene.tree(&mut rng, point(-15.3, 26.1), 1.85);
        scene.meadow(&mut rng);
        scene
    }

    fn quad(&mut self, a: Vertex, b: Vertex, c: Vertex, d: Vertex) {
        self.mesh.extend([a, b, c, a, c, d]);
    }

    fn ground(&mut self) {
        let sample = |i: usize, j: usize| {
            let z = 1.0 + 34.0 * (j as f32 / 96.0).powi(2);
            let x = (i as f32 / 192.0 - 0.5) * 4.6 * z;
            vertex(point(x, z), vec3(0.18, 0.39, 0.19), 0.0, 1.0)
        };
        for j in 0..96 {
            for i in 0..192 {
                self.quad(
                    sample(i, j),
                    sample(i + 1, j),
                    sample(i + 1, j + 1),
                    sample(i, j + 1),
                );
            }
        }
    }

    fn ridges(&mut self, rng: &mut Random) {
        let layers = [
            (116.0, 0.158, 0.094, vec3(0.51, 0.73, 0.79)),
            (93.0, 0.107, 0.077, vec3(0.36, 0.63, 0.69)),
            (68.0, 0.074, 0.064, vec3(0.26, 0.55, 0.56)),
            (49.0, 0.034, 0.040, vec3(0.27, 0.52, 0.38)),
            (38.0, 0.017, 0.036, vec3(0.48, 0.69, 0.28)),
        ];
        for (i, (z, height, amp, tone)) in layers.into_iter().enumerate() {
            let k = i as f32;
            let mut last = None;
            let mut fine = 0.0;
            for j in 0..=1700 {
                let t = -2.3 + j as f32 * 4.6 / 1700.0;
                fine = fine * 0.88 + rng.range(-0.002, 0.002);
                let mut h = height
                    + amp
                        * (0.63 * (t * 6.4 + k * 3.43).cos()
                            + 0.31 * (t * 13.0 + k * 1.83).sin()
                            + 0.14 * (t * 30.0 + k * 0.52).cos());
                if i < 3 {
                    h += fine + 0.005 * (t * 74.0 + k).sin();
                }
                let p = vec3(t * z, h * z + 1.5, z);
                let shade = 0.96 + 0.04 * (t * 32.0 + k * 1.6).sin();
                let top = vertex(p, tone * shade, 0.0, 2.0);
                let bottom = vertex(
                    vec3(t * z, -0.17 * z, z),
                    tone.lerp(vec3(0.88, 0.94, 0.77), 0.50),
                    0.0,
                    2.0,
                );
                if let Some((a, b)) = last {
                    self.quad(a, b, bottom, top);
                }
                last = Some((top, bottom));
                if (i == 2 || i == 3) && rng.unit() < 0.67 {
                    let s = rng.range(0.002, 0.010) * z;
                    let c = tone * rng.range(0.87, 1.04);
                    self.tuft(rng, p + vec3(0.0, 0.0, -0.1), vec3(s, 1.25 * s, 0.03), c, 7);
                }
            }
        }
    }

    // Clusters of small, irregular, faceted crowns give the trees a painted edge.
    fn tuft(&mut self, rng: &mut Random, p: Vec3, r: Vec3, c: Vec3, sides: usize) {
        let center = vertex(p - Vec3::Z * r.z, c, 0.0, 2.0);
        let mut edge = |a: f32| {
            let offset = vec3(a.cos(), a.sin(), 0.0) * r * rng.range(0.82, 1.18);
            vertex(
                p + offset,
                c * (1.0 + 0.11 * a.sin() - 0.06 * a.cos()),
                0.0,
                2.0,
            )
        };
        let first = edge(0.0);
        let mut last = first;
        for i in 1..=sides {
            let next = if i == sides {
                first
            } else {
                edge(TAU * i as f32 / sides as f32)
            };
            self.mesh.extend([center, last, next]);
            last = next;
        }
    }

    fn tree(&mut self, rng: &mut Random, base: Vec3, height: f32) {
        let bark = vec3(0.21, 0.21, 0.14);
        let fork = base + vec3(0.038, 0.40, 0.0) * height;
        self.stem(base, fork, 0.036 * height, 0.018 * height, bark, 0.0, 0.0);
        for i in 0..11 {
            let x = (i as f32 - 5.0) * 0.082;
            let h = 0.87 - 1.25 * x * x + rng.range(-0.08, 0.05);
            let crown = base + vec3(x + 0.07, h, rng.range(-0.17, 0.17)) * height;
            let middle = fork.lerp(crown, 0.5) + vec3(rng.range(-0.06, 0.06), -0.045, 0.0) * height;
            self.stem(fork, middle, 0.015 * height, 0.008 * height, bark, 0.0, 0.0);
            self.stem(
                middle,
                crown,
                0.009 * height,
                0.003 * height,
                bark,
                0.0,
                0.0,
            );
            let size = rng.range(0.125, 0.19) * height;
            for _ in 0..85 {
                let a = rng.unit() * TAU;
                let b = rng.range(-1.0, 1.0);
                let v = (1.0 - b * b).sqrt();
                let dir = vec3(a.cos() * v, b, a.sin() * v);
                let p = crown + dir * vec3(1.12, 0.87, 1.0) * size;
                let light = (dir.dot(vec3(-0.57, 0.78, -0.22)) + h - 0.83).clamp(0.0, 1.0);
                let c = vec3(0.055, 0.245, 0.16).lerp(vec3(0.62, 0.78, 0.17), light.powi(2))
                    * rng.range(0.86, 1.1);
                let s = rng.range(0.16, 0.43) * size;
                self.tuft(rng, p, vec3(1.25 * s, s * 0.81, s * 0.55), c, 10);
                for _ in 0..5 {
                    let q = p + vec3(rng.range(-1.12, 1.1), rng.range(-0.65, 0.80), -0.5) * s;
                    let leaf = vec3(0.29, 0.14, 0.09) * s;
                    let highlight = c * rng.range(0.83, 1.35);
                    self.tuft(rng, q, leaf, highlight, 5);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn stem(&mut self, p: Vec3, q: Vec3, w: f32, end: f32, c: Vec3, f: f32, g: f32) {
        let normal = vec3(q.y - p.y, p.x - q.x, 0.0).normalize_or_zero();
        self.quad(
            vertex(p - normal * w, c, f, 0.0),
            vertex(p + normal * w, c * 0.83, f, 0.0),
            vertex(q + normal * end, c * 0.94, g, 0.0),
            vertex(q - normal * end, c * 1.08, g, 0.0),
        );
    }

    fn meadow(&mut self, rng: &mut Random) {
        for i in 0..135 {
            let z = 1.0 + i as f32 * 0.20;
            let density = 480.0 / (1.0 + 0.072 * z * z);
            let span = 2.15 * z + 0.35;
            let count = (density * 0.4 * span) as usize;
            for _ in 0..count {
                let x = rng.range(-span, span);
                let root = point(x, rng.range(z, z + 0.2));
                let patch = (x * 2.7 + z * 1.7).sin() * (z * 3.1 - x * 0.9).cos();
                let height = rng.range(0.38, 0.88) + 0.12 * patch;
                let width = rng.range(0.010, 0.022) * (1.0 + z * 0.21);
                let bend = rng.range(-0.47, 0.38);
                let tint = rng.unit();
                self.blades.push(Blade {
                    root: root.to_array(),
                    height,
                    shape: [width, bend, tint, rng.unit()],
                });
                if z < 10.0 && rng.unit() < 0.017 {
                    self.ear(rng, root, height + 0.38);
                }
            }
        }
        // Wildflowers grow in small patches between the taller stalks.
        for _ in 0..135 {
            let z = rng.range(1.7, 12.5);
            let x = z * rng.range(-1.27, 1.27);
            let kind = rng.unit();
            let color = if kind < 0.58 {
                vec3(1.0, 0.99, 0.87)
            } else if kind < 0.88 {
                vec3(1.0, 0.76, 0.13)
            } else {
                vec3(1.0, 0.37, 0.24)
            };
            let count = rng.range(3.0, 10.0) as usize;
            for _ in 0..count {
                let p = point(x + rng.range(-0.30, 0.30), z + rng.range(-0.23, 0.23));
                self.flower(rng, p, color);
            }
        }
    }

    fn ear(&mut self, rng: &mut Random, root: Vec3, height: f32) {
        let bend = rng.range(-0.33, 0.27);
        let color = vec3(0.94, 0.87, 0.40).lerp(vec3(0.65, 0.81, 0.24), rng.unit());
        let at = |t: f32| root + vec3(bend * t * t, t, 0.0) * height;
        let flex = |t: f32| t * t * height;
        for i in 0..7 {
            let t = i as f32 / 7.0;
            let u = (i + 1) as f32 / 7.0;
            self.stem(
                at(t),
                at(u),
                0.0036,
                0.0036,
                color * (0.6 + t * 0.39),
                flex(t),
                flex(u),
            );
        }
        for i in 0..14 {
            let t = 0.81 + i as f32 * 0.014;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let p = at(t);
            let q = at(t + 0.045) + vec3(0.018 * side, 0.0, 0.0);
            let b = p.lerp(q, 0.45);
            let tone = color * rng.range(0.93, 1.18);
            self.stem(p, b, 0.002, 0.008, tone, flex(t), flex(t + 0.02));
            self.stem(b, q, 0.008, 0.0007, tone, flex(t + 0.02), flex(t + 0.045));
        }
    }

    fn flower(&mut self, rng: &mut Random, p: Vec3, c: Vec3) {
        let h = rng.range(0.57, 0.97);
        let r = rng.range(0.021, 0.049);
        let head = p + vec3(rng.range(-0.17, 0.17), h, 0.0);
        self.stem(p, head, 0.004, 0.002, vec3(0.46, 0.65, 0.18), 0.0, h);
        let tilt = rng.range(0.45, 0.95);
        let axis = vec3(0.0, tilt, (1.0 - tilt * tilt).sqrt());
        let angle = rng.unit() * TAU;
        for j in 0..7 {
            let a = angle + TAU * j as f32 / 7.0;
            let dir = (Vec3::X * a.cos() + axis * a.sin()) * r;
            let right = (Vec3::X * a.sin() - axis * a.cos()) * 0.27 * r;
            let b = head + dir * 0.74;
            self.quad(
                vertex(head, c * 0.79, h, 0.0),
                vertex(b - right, c, h, 0.0),
                vertex(head + dir, c * 1.12, h, 0.0),
                vertex(b + right, c, h, 0.0),
            );
        }
        let center = head - Vec3::Z * r * 0.46;
        let orange = vec3(1.0, 0.63, 0.09);
        self.stem(
            center - Vec3::Y * r * 0.27,
            center + Vec3::Y * r * 0.27,
            r * 0.26,
            r * 0.26,
            orange,
            h,
            h,
        );
    }
}
