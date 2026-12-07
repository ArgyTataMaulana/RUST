use crate::math::Rect;

/// Links pressure plates (`a`/`b`/`c`) to doors (`A`/`B`/`C`) and lasers (`1`/`2`/`3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Channel(pub u8);

/// Floor switch activated whenever the player or any active echo overlaps it.
#[derive(Debug, Clone)]
pub struct PressurePlate {
    pub rect: Rect,
    pub channel: Channel,
    pub pressed: bool,
}

impl PressurePlate {
    pub fn new(tile_rect: Rect, channel: Channel) -> Self {
        let inset = 6.0;
        Self {
            rect: Rect::new(
                tile_rect.x + inset,
                tile_rect.y + inset,
                tile_rect.w - inset * 2.0,
                tile_rect.h - inset * 2.0,
            ),
            channel,
            pressed: false,
        }
    }
}

/// Solid gate that blocks movement while closed and opens when its channel is active.
#[derive(Debug, Clone)]
pub struct Door {
    pub rect: Rect,
    pub channel: Channel,
    pub is_open: bool,
}

impl Door {
    pub fn new(tile_rect: Rect, channel: Channel) -> Self {
        Self {
            rect: tile_rect,
            channel,
            is_open: false,
        }
    }
}

/// Lethal laser tile active by default; deactivates while its linked channel is pressed.
#[derive(Debug, Clone)]
pub struct LaserGate {
    pub rect: Rect,
    pub channel: Channel,
    pub is_active: bool,
}

impl LaserGate {
    pub fn new(tile_rect: Rect, channel: Channel) -> Self {
        let inset = 4.0;
        Self {
            rect: Rect::new(
                tile_rect.x + inset,
                tile_rect.y + inset,
                tile_rect.w - inset * 2.0,
                tile_rect.h - inset * 2.0,
            ),
            channel,
            is_active: true,
        }
    }

    pub fn update(&mut self, plates: &[PressurePlate]) {
        self.is_active = !is_channel_active(plates, self.channel);
    }

    pub fn hits(&self, entity_bounds: Rect) -> bool {
        self.is_active && self.rect.overlaps(entity_bounds)
    }
}

/// Returns `true` if `channel` has at least one plate and **all** of them are currently pressed.
pub fn is_channel_active(plates: &[PressurePlate], channel: Channel) -> bool {
    let mut found = false;
    for plate in plates {
        if plate.channel == channel {
            found = true;
            if !plate.pressed {
                return false;
            }
        }
    }
    found
}
