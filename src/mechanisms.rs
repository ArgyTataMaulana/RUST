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

/// Goal tile that completes the level when reached by the live player while unlocked.
#[derive(Debug, Clone)]
pub struct ExitPortal {
    pub rect: Rect,
    pub required_channel: Option<Channel>,
    pub unlocked: bool,
}

impl ExitPortal {
    pub fn new(tile_rect: Rect, required_channel: Option<Channel>) -> Self {
        let inset = 8.0;
        Self {
            rect: Rect::new(
                tile_rect.x + inset,
                tile_rect.y + inset,
                tile_rect.w - inset * 2.0,
                tile_rect.h - inset * 2.0,
            ),
            required_channel,
            unlocked: required_channel.is_none(),
        }
    }

    pub fn update(&mut self, plates: &[PressurePlate]) {
        self.unlocked = match self.required_channel {
            Some(ch) => is_channel_active(plates, ch),
            None => true,
        };
    }

    pub fn reached_by(&self, player_bounds: Rect) -> bool {
        self.unlocked && self.rect.overlaps(player_bounds)
    }
}

/// Evaluates every pressure plate against a list of actor bounding boxes, then
/// refreshes all linked doors, laser gates, and the exit portal.
pub fn evaluate_mechanisms(
    actor_bounds: &[Rect],
    plates: &mut [PressurePlate],
    doors: &mut [Door],
    lasers: &mut [LaserGate],
    portal: &mut ExitPortal,
) {
    for plate in plates.iter_mut() {
        plate.pressed = actor_bounds.iter().any(|b| plate.rect.overlaps(*b));
    }
    for door in doors.iter_mut() {
        door.is_open = is_channel_active(plates, door.channel);
    }
    for laser in lasers.iter_mut() {
        laser.update(plates);
    }
    portal.update(plates);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_requires_all_plates_to_be_pressed() {
        let mut plates = vec![
            PressurePlate::new(Rect::new(0.0, 0.0, 48.0, 48.0), Channel(0)),
            PressurePlate::new(Rect::new(48.0, 0.0, 48.0, 48.0), Channel(0)),
        ];
        plates[0].pressed = true;
        assert!(!is_channel_active(&plates, Channel(0)));

        plates[1].pressed = true;
        assert!(is_channel_active(&plates, Channel(0)));
    }

    #[test]
    fn evaluate_opens_door_and_disables_laser() {
        let mut plates = vec![PressurePlate::new(
            Rect::new(0.0, 0.0, 48.0, 48.0),
            Channel(1),
        )];
        let mut doors = vec![Door::new(Rect::new(96.0, 0.0, 48.0, 48.0), Channel(1))];
        let mut lasers = vec![LaserGate::new(Rect::new(144.0, 0.0, 48.0, 48.0), Channel(1))];
        let mut portal = ExitPortal::new(Rect::new(192.0, 0.0, 48.0, 48.0), None);

        // No actor on plate
        evaluate_mechanisms(&[], &mut plates, &mut doors, &mut lasers, &mut portal);
        assert!(!doors[0].is_open);
        assert!(lasers[0].is_active);
        assert!(portal.unlocked);

        // Actor overlaps plate
        let actor = Rect::new(10.0, 10.0, 28.0, 28.0);
        evaluate_mechanisms(&[actor], &mut plates, &mut doors, &mut lasers, &mut portal);
        assert!(doors[0].is_open);
        assert!(!lasers[0].is_active);
        assert!(!lasers[0].hits(Rect::new(150.0, 10.0, 28.0, 28.0)));
    }
}
