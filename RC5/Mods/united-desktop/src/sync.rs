#[derive(Clone, Default)]
pub(super) struct Wardrobe {
    pub peers: std::collections::BTreeMap<u32, Peer>,
    pub ready: u16,
    registered: bool,
    cooldown: u8,
    sent: Option<u64>,
    refresh: u16,
}
#[derive(Clone)]
pub(super) struct Peer {
    uuid: u128,
    pub look: Look,
    life: u16,
    pub steps: Footwork,
}
impl Wardrobe {
    fn accept(&mut self, s: &str) -> bool {
        if s == "ready36" {
            self.ready = 360;
            return true;
        }
        if let Some(id) = s.strip_prefix("hide36 ") {
            if let Ok(i) = id.parse() {
                self.peers.remove(&i);
            }
            return true;
        }
        let Some(rest) = s.strip_prefix("look36 ") else {
            return false;
        };
        if self.ready == 0 || rest.len() > 70 {
            return true;
        }
        let mut fields = rest.split(' ');
        let (Some(id), Some(uuid), Some(code), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return true;
        };
        let (Ok(id), Ok(uuid), Ok(n)) = (
            id.parse::<u32>(),
            u128::from_str_radix(&uuid.replace('-', ""), 16),
            code.parse::<u64>(),
        ) else {
            return true;
        };
        let look = Look::decode(n);
        if look.encode() != n || uuid == 0 {
            return true;
        }
        if let Some(peer) = self.peers.get_mut(&id) {
            if peer.uuid == uuid {
                peer.life = 360;
                peer.look = look;
                return true;
            }
        } else if self.peers.len() >= 256 {
            return true;
        }
        self.peers.insert(
            id,
            Peer {
                uuid,
                look,
                life: 360,
                steps: Footwork::default(),
            },
        );
        true
    }
    pub fn remote(&self, h: &dyn ClientHost, id: u32) -> Option<Look> {
        let p = self.peers.get(&id)?;
        let e = h.entity(id)?;
        (e.known_uuid(h) == Some(p.uuid) && e.is_invisible(h) != Some(true)).then_some(p.look)
    }
    pub fn tick(&mut self, h: &mut dyn ClientHost, look: Look) {
        if !self.registered
            && h.local_player().is_some()
            && h.client_session()
                .client_server()
                .is_some_and(|s| !s.integrated_local)
        {
            let reg = b"minecraft:register";
            let mut b = vec![reg.len() as u8];
            b.extend(reg);
            b.extend(CHANNEL.as_bytes());
            self.registered = h
                .send_packet(ServerboundPlayPacket::new(
                    Identifier::parse("minecraft:custom_payload").unwrap(),
                    b,
                ))
                .is_ok();
        }
        if self.ready == 0 {
            return;
        }
        self.ready -= 1;
        if self.ready == 0 {
            *self = Self::default();
            return;
        }
        self.peers.retain(|&id, p| {
            p.life -= 1;
            if p.look.steps != 0 || p.steps.kind != 0 {
                let e = h
                    .entity(id)
                    .filter(|e| e.known_uuid(h) == Some(p.uuid) && e.is_invisible(h) != Some(true));
                p.steps.sample(
                    e.and_then(|e| e.position(h)),
                    e.and_then(|e| e.on_ground(h)).unwrap_or(false),
                    p.look.steps,
                );
            }
            p.life > 0
        });
        self.cooldown = self.cooldown.saturating_sub(1);
        self.refresh = self.refresh.saturating_sub(1);
        let code = look.encode();
        if self.cooldown == 0
            && (Some(code) != self.sent || self.refresh == 0)
            && h.local_player().is_some()
        {
            self.cooldown = 12;
            let pkt = ServerboundPlayPacket::new(
                Identifier::parse("minecraft:custom_payload").unwrap(),
                wire(&format!("wear36 {code}")),
            );
            if h.send_packet(pkt).is_ok() {
                self.sent = Some(code);
                self.refresh = 160
            }
        }
    }
}
#[test]
fn wardrobe_protocol() {
    let mut w = Wardrobe::default();
    let mut a = Look::default();
    a.toggle(19);
    a.toggle(38);
    let msg = format!(
        "look36 17 11111111-2222-3333-4444-555555555555 {}",
        a.encode()
    );
    w.accept(&msg);
    assert!(w.peers.is_empty());
    w.accept("ready36");
    w.accept(&msg);
    assert_eq!(w.peers[&17].look, a);
    w.accept("look36 17 01 18446744073709551615");
    assert_eq!(w.peers[&17].look, a);
    w.accept("hide36 17");
    assert!(w.peers.is_empty());
}
