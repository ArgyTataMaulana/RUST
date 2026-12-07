use std::f32::consts::TAU;

use crate::math::Vec2;

/// RGBA color tuple stored in `[0.0, 1.0]` range to keep simulation independent of Macroquad.
pub type Rgba = (f32, f32, f32, f32);

#[derive(Debug, Clone)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub radius: f32,
    pub color: Rgba,
}

impl Particle {
    pub fn alpha_ratio(&self) -> f32 {
        (self.life / self.max_life).clamp(0.0, 1.0)
    }
}

/// Lightweight deterministic particle emitter for trails, rewind rings, deaths, and victory.
#[derive(Debug, Clone, Default)]
pub struct ParticleSystem {
    pub items: Vec<Particle>,
}

impl ParticleSystem {
    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn spawn_trail(&mut self, pos: Vec2, radius: f32, life: f32, color: Rgba) {
        self.items.push(Particle {
            pos,
            vel: Vec2::ZERO,
            life,
            max_life: life,
            radius,
            color,
        });
    }

    pub fn spawn_burst(&mut self, origin: Vec2, count: usize, speed: f32, radius: f32, color: Rgba) {
        if count == 0 {
            return;
        }
        for i in 0..count {
            let angle = (i as f32 / count as f32) * TAU;
            let ring_scale = if i % 2 == 0 { 1.0 } else { 0.58 };
            let vel = Vec2::new(angle.cos(), angle.sin()) * (speed * ring_scale);
            self.items.push(Particle {
                pos: origin,
                vel,
                life: 0.42,
                max_life: 0.42,
                radius,
                color,
            });
        }
    }

    pub fn update(&mut self, dt: f32) {
        for p in &mut self.items {
            p.pos = p.pos + p.vel * dt;
            p.vel = p.vel * 0.92;
            p.life -= dt;
        }
        self.items.retain(|p| p.life > 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particles_decay_and_prune() {
        let mut sys = ParticleSystem::default();
        sys.spawn_burst(Vec2::new(10.0, 10.0), 8, 100.0, 4.0, (0.0, 1.0, 1.0, 1.0));
        assert_eq!(sys.items.len(), 8);

        for _ in 0..40 {
            sys.update(1.0 / 60.0);
        }
        assert!(sys.items.is_empty());
    }
}
