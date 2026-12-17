use crate::{abi::Api, config::Config};
use std::sync::atomic::{AtomicBool, Ordering};

const PLAYER: u64 = 0x6471F11FF69D8A77;
const EXISTS: u64 = 0xD1F0E9882BD42914;
const DEAD: u64 = 0x18AFB44582A4E077;
const VEHICLE: u64 = 0xE5D157829F6B52FE;
const SWIMMING: u64 = 0xED6A4B3D621CD89C;
const UNDERWATER: u64 = 0xAC66D0CB3FDB7965;
const RAGDOLL: u64 = 0xA7E3A4AAB81B1688;
const FALLING: u64 = 0x0E3B205C046D5EFD;
const FALLING_OVER: u64 = 0x79213F09C1A6D2FB;
const CLIMBING: u64 = 0xB74019DCAC1734B0;
const VAULTING: u64 = 0x0A8CF4A1EE838F2E;
const SHOOTING: u64 = 0x32F80E5ECB9E97D7;
const PHONE: u64 = 0x7D0DA88AD501AD08;
const COORDS: u64 = 0x6C660BB25792A0F9;
const FORWARD: u64 = 0xA44F6468DBED263F;
const HEADING: u64 = 0x91D0AAF83DCF226A;
const NEARBY: u64 = 0x8173B594DC070A03;
const CLOSEST: u64 = 0x58807E9B3CC54789;
const IS_PED: u64 = 0xD225B15A307E896E;
const IS_PLAYER: u64 = 0x73934974EDACB3CB;
const HUMAN: u64 = 0x566D8862467FF9E2;
const USING_SCENARIO: u64 = 0x7F07AEBCA854B5CF;
const ACTIVE_SCENARIO: u64 = 0x7D37D33C55ECA06B;
const HAS_SCENARIO: u64 = 0x37863328D6A1C331;
const CLEAR: u64 = 0xE9500D321E10C3ED;
const CLEAR_NOW: u64 = 0x834CDF67555CB075;
const NORMAL_EXIT: u64 = 0xB0D524675C56D663;
const IMMEDIATE_EXIT: u64 = 0xADDBC5CF0E3FC5AC;
const IN_PLACE: u64 = 0xEDD6EAB0ADB4ABC9;
const AT_POSITION: u64 = 0xCB50C32EB2E09E03;
const PERSCHAR: u64 = 0x9A7C26AEB0891C98;
const PERS_PED: u64 = 0x9351E011CE38F58E;
const MALE: u64 = 0x8B7745B99260A055;
const LOS: u64 = 0xD2DC5E5303200848;
const GROUP: u64 = 0x9D26A0FB82422FB7;
const DEFAULT_GROUP: u64 = 0xE84E1C71BD022F0F;
const BLOCK: u64 = 0x9268240B607556B2;
const KEEP: u64 = 0xF043FD1068E2C789;
const TURN: u64 = 0xEEACAC53A52DC2BF;
const FLEE: u64 = 0x9202831602BAE8A5;
const COWER: u64 = 0x716F71EAC14E0161;
const COMBAT: u64 = 0xF8453B7B0E991B7B;
const WANTED: u64 = 0x88C97E5E37D82C5F;

fn expected_returns(hash: u64) -> u32 {
    match hash {
        PLAYER | VEHICLE | PERSCHAR | PERS_PED | COORDS | FORWARD => 2,
        EXISTS | DEAD | SWIMMING | UNDERWATER | RAGDOLL | FALLING | FALLING_OVER | CLIMBING
        | VAULTING | SHOOTING | PHONE | HEADING | CLOSEST | IS_PED | IS_PLAYER | HUMAN
        | USING_SCENARIO | ACTIVE_SCENARIO | HAS_SCENARIO | MALE | LOS | GROUP | DEFAULT_GROUP => 1,
        _ => 0,
    }
}

#[repr(C, align(16))]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Entity {
    pub a: u64,
    pub b: u64,
}
impl Entity {
    fn valid(self) -> bool {
        self.a != 0 || self.b != 0
    }
}

#[derive(Clone, Copy, Default)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
    w: f32,
}

trait Cells {
    fn append(&self, out: &mut Vec<u64>);
}
impl Cells for Entity {
    fn append(&self, out: &mut Vec<u64>) {
        out.extend([self.a, self.b]);
    }
}
impl Cells for Vec3 {
    fn append(&self, out: &mut Vec<u64>) {
        out.push(self.x.to_bits() as u64 | ((self.y.to_bits() as u64) << 32));
        out.push(self.z.to_bits() as u64 | ((self.w.to_bits() as u64) << 32));
    }
}
impl Cells for u64 {
    fn append(&self, out: &mut Vec<u64>) {
        out.push(*self);
    }
}
impl Cells for u32 {
    fn append(&self, out: &mut Vec<u64>) {
        out.push(*self as u64);
    }
}
impl Cells for i32 {
    fn append(&self, out: &mut Vec<u64>) {
        out.push(*self as u32 as u64);
    }
}
impl Cells for f32 {
    fn append(&self, out: &mut Vec<u64>) {
        out.push(self.to_bits() as u64);
    }
}

macro_rules! native {
    ($api:expr, $hash:expr $(, $arg:expr)* $(,)?) => {{
        #[allow(unused_mut)]
        let mut args = Vec::new();
        $(Cells::append(&$arg, &mut args);)*
        $api.call($hash, &args, expected_returns($hash))
    }};
}
fn ent(result: [u64; 4]) -> Entity {
    Entity {
        a: result[0],
        b: result[1],
    }
}
fn vec3(result: [u64; 4]) -> Vec3 {
    Vec3 {
        x: f32::from_bits(result[0] as u32),
        y: f32::from_bits((result[0] >> 32) as u32),
        z: f32::from_bits(result[1] as u32),
        w: f32::from_bits((result[1] >> 32) as u32),
    }
}
fn yes(r: [u64; 4]) -> bool {
    r[0] as u32 != 0
}
type Result<T> = std::result::Result<T, String>;

fn valid(api: Api, ped: Entity) -> Result<bool> {
    Ok(ped.valid() && yes(native!(api, EXISTS, ped)?))
}
fn in_vehicle(api: Api, ped: Entity) -> Result<bool> {
    Ok(ent(native!(api, VEHICLE, ped, 0i32)?).valid())
}
fn using_scenario(api: Api, ped: Entity) -> Result<bool> {
    Ok(yes(native!(api, USING_SCENARIO, ped, 0i32)?)
        || yes(native!(api, ACTIVE_SCENARIO, ped, 0i32)?)
        || yes(native!(api, HAS_SCENARIO, ped)?))
}
fn persistent_ped(api: Api, hash: u32) -> Result<Entity> {
    let c = ent(native!(api, PERSCHAR, hash)?);
    if c.valid() {
        Ok(ent(native!(api, PERS_PED, c)?))
    } else {
        Ok(Entity::default())
    }
}
fn can_start(api: Api, ped: Entity) -> Result<bool> {
    if yes(native!(api, DEAD, ped)?) || in_vehicle(api, ped)? {
        return Ok(false);
    }
    for hash in [
        SWIMMING,
        UNDERWATER,
        RAGDOLL,
        FALLING,
        FALLING_OVER,
        CLIMBING,
        VAULTING,
        SHOOTING,
    ] {
        if yes(native!(api, hash, ped)?) {
            return Ok(false);
        }
    }
    Ok(!yes(native!(api, PHONE, ped, 0i32)?))
}
fn allowed(api: Api, ped: Entity, cfg: &Config) -> Result<bool> {
    if !cfg.jason_only {
        return Ok(true);
    }
    let lucia = persistent_ped(api, 0xD058819F)?;
    if lucia.valid() && lucia == ped {
        return Ok(false);
    }
    let jason = persistent_ped(api, 0x072B3FF4)?;
    Ok((jason.valid() && jason == ped) || yes(native!(api, MALE, ped)?))
}
fn start(api: Api, ped: Entity, anywhere: bool) -> Result<()> {
    native!(api, CLEAR, ped, 1i32, 0i32)?;
    if anywhere {
        let position = vec3(native!(api, COORDS, ped, 0i32)?);
        let heading = f32::from_bits(native!(api, HEADING, ped)?[0] as u32);
        native!(
            api,
            AT_POSITION,
            ped,
            0xA1FE7ED0u32,
            position,
            heading,
            -1i32,
            0i32,
            1i32,
            0i32,
            -1.0f32,
            0i32
        )?;
    } else {
        native!(
            api,
            IN_PLACE,
            ped,
            0xA1FE7ED0u32,
            -1i32,
            1i32,
            0i32,
            -1.0f32,
            0i32
        )?;
    }
    Ok(())
}

fn distance(a: Vec3, b: Vec3) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}
fn direct_hit(origin: Vec3, forward: Vec3, target: Vec3, seated: bool) -> bool {
    let dx = target.x - origin.x;
    let dy = target.y - origin.y;
    let dist = dx.hypot(dy);
    let length = forward.x.hypot(forward.y);
    if length < 0.01 {
        return false;
    }
    let facing = if dist <= 0.05 {
        1.0
    } else {
        (dx * forward.x + dy * forward.y) / (dist * length)
    };
    dist >= 0.2
        && dist <= if seated { 3.2 } else { 2.6 }
        && (target.z - origin.z).abs() <= 1.8
        && facing >= if seated { 0.72 } else { 0.78 }
}
fn roll(ped: Entity) -> u32 {
    let x = ped.a ^ 0x9E3779B97F4A7C15u64.wrapping_mul(ped.b);
    let x = 0xBF58476D1CE4E5B9u64.wrapping_mul(x ^ (x >> 30));
    ((x ^ (x >> 27)) % 100) as u32
}
fn joaat(s: &str) -> u32 {
    let mut h = 0u32;
    for c in s.bytes() {
        h = h.wrapping_add(c.to_ascii_lowercase() as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

#[cfg(windows)]
mod memory {
    use super::Entity;
    use std::{ffi::c_void, mem::size_of};
    #[repr(C)]
    struct MemoryInfo {
        base: *const c_void,
        allocation_base: *const c_void,
        allocation_protect: u32,
        partition_id: u16,
        region_size: usize,
        state: u32,
        protect: u32,
        kind: u32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualQuery(address: *const c_void, info: *mut MemoryInfo, len: usize) -> usize;
    }
    fn readable(address: usize, len: usize) -> bool {
        let Some(end) = address.checked_add(len) else {
            return false;
        };
        if address < 0x10000 {
            return false;
        }
        let mut cursor = address;
        while cursor < end {
            let mut info: MemoryInfo = unsafe { std::mem::zeroed() };
            if unsafe { VirtualQuery(cursor as *const c_void, &mut info, size_of::<MemoryInfo>()) }
                == 0
                || info.state != 0x1000
                || info.protect & 0x101 != 0
                || info.protect & 0xee == 0
            {
                return false;
            }
            let Some(next) = (info.base as usize).checked_add(info.region_size) else {
                return false;
            };
            if next <= cursor {
                return false;
            }
            cursor = next;
        }
        true
    }
    pub fn copy_array(address: usize) -> Option<Vec<Entity>> {
        if !readable(address, 40) {
            return None;
        }
        // The script heap owns this array until the next yield; copy it during this tick.
        let count = unsafe { ((address + 8) as *const u32).read_unaligned() } as usize;
        let stride = unsafe { ((address + 16) as *const u32).read_unaligned() };
        if count > 512 || stride != 16 || !readable(address + 40, count * 16) {
            return None;
        }
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let p = (address + 40 + i * 16) as *const u64;
            out.push(Entity {
                a: unsafe { p.read_unaligned() },
                b: unsafe { p.add(1).read_unaligned() },
            });
        }
        Some(out)
    }
}
#[cfg(unix)]
mod memory {
    use super::Entity;

    fn readable(address: usize, len: usize, maps: &str) -> bool {
        let Some(end) = address.checked_add(len) else {
            return false;
        };
        if address < 0x10000 {
            return false;
        }
        let mut cursor = address;
        for line in maps.lines() {
            let mut fields = line.split_whitespace();
            let (Some(range), Some(perms)) = (fields.next(), fields.next()) else {
                continue;
            };
            let Some((start, stop)) = range.split_once('-') else {
                continue;
            };
            let (Ok(start), Ok(stop)) = (
                usize::from_str_radix(start, 16),
                usize::from_str_radix(stop, 16),
            ) else {
                continue;
            };
            if cursor >= start && cursor < stop {
                if !perms.starts_with('r') {
                    return false;
                }
                cursor = stop;
                if cursor >= end {
                    return true;
                }
            }
        }
        cursor >= end
    }

    pub fn copy_array(address: usize) -> Option<Vec<Entity>> {
        let maps = std::fs::read_to_string("/proc/self/maps").ok()?;
        if !readable(address, 40, &maps) {
            return None;
        }
        let count = unsafe { ((address + 8) as *const u32).read_unaligned() } as usize;
        let stride = unsafe { ((address + 16) as *const u32).read_unaligned() };
        if count > 512 || stride != 16 || !readable(address + 40, count * 16, &maps) {
            return None;
        }
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let p = (address + 40 + i * 16) as *const u64;
            out.push(Entity {
                a: unsafe { p.read_unaligned() },
                b: unsafe { p.add(1).read_unaligned() },
            });
        }
        Some(out)
    }
}

fn nearby(api: Api, player: Entity, pos: Vec3) -> Result<Vec<Entity>> {
    let mut array: u64 = 0;
    let nearby_result = native!(
        api,
        NEARBY,
        player,
        (&mut array as *mut u64 as usize) as u64,
        -1i32
    );
    let candidates = match nearby_result {
        Ok(_) => memory::copy_array(array as usize),
        Err(error) => {
            static WARNED_NATIVE: AtomicBool = AtomicBool::new(false);
            if !WARNED_NATIVE.swap(true, Ordering::Relaxed) {
                api.log(
                    3,
                    &format!("VIPiss: nearby native failed, using closest-ped fallback: {error}"),
                );
            }
            None
        }
    };
    let candidates = match candidates {
        Some(v) => v,
        None => {
            static WARNED_ARRAY: AtomicBool = AtomicBool::new(false);
            if !WARNED_ARRAY.swap(true, Ordering::Relaxed) {
                api.log(
                    3,
                    "VIPiss: nearby array unavailable; using closest-ped fallback",
                );
            }
            let mut list = Vec::new();
            for i in -1..8 {
                let mut center = pos;
                if i >= 0 {
                    let angle = i as f32 * std::f32::consts::FRAC_PI_4;
                    center.x += angle.cos() * 6.0;
                    center.y += angle.sin() * 6.0;
                }
                let mut ped = Entity::default();
                if yes(native!(
                    api,
                    CLOSEST,
                    center,
                    5.0f32,
                    1i32,
                    1i32,
                    (&mut ped as *mut Entity as usize) as u64,
                    0i32,
                    0i32,
                    0i32,
                    0i32
                )?) {
                    list.push(ped);
                }
            }
            list
        }
    };
    let mut found = Vec::new();
    for ped in candidates {
        if found.len() >= 24 {
            break;
        }
        if !ped.valid()
            || ped == player
            || found.contains(&ped)
            || !valid(api, ped)?
            || !yes(native!(api, IS_PED, ped)?)
            || yes(native!(api, IS_PLAYER, ped)?)
            || !yes(native!(api, HUMAN, ped)?)
            || yes(native!(api, DEAD, ped)?)
        {
            continue;
        }
        if distance(vec3(native!(api, COORDS, ped, 0i32)?), pos) <= 10.0 {
            found.push(ped);
        }
    }
    Ok(found)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reaction {
    Witness,
    Scenario,
    Flee,
    HitFlee,
    Cower,
    Fight,
    Companion,
}
struct Reacted {
    ped: Entity,
    kind: Reaction,
    at: u64,
    blocked: bool,
}
#[derive(Default)]
pub struct State {
    active: bool,
    exiting: bool,
    fallback_checked: bool,
    started: u64,
    exit_started: u64,
    last_scan: u64,
    reacted: Vec<Reacted>,
}

#[derive(Default)]
pub struct Input {
    pub pressed: bool,
    pub held: bool,
    pub cancel: bool,
    pub walk: bool,
}

impl State {
    fn cleanup(&mut self, api: Api) -> Result<()> {
        while let Some(entry) = self.reacted.pop() {
            if !valid(api, entry.ped)? || yes(native!(api, DEAD, entry.ped)?) {
                continue;
            }
            if matches!(
                entry.kind,
                Reaction::Witness | Reaction::Scenario | Reaction::Cower | Reaction::Companion
            ) {
                if entry.blocked {
                    native!(api, BLOCK, entry.ped, 0i32)?;
                    native!(api, KEEP, entry.ped, 0i32)?;
                }
                native!(api, CLEAR, entry.ped, 0i32)?;
            } else if entry.blocked {
                native!(api, BLOCK, entry.ped, 0i32)?;
            }
        }
        Ok(())
    }

    fn react(
        &mut self,
        api: Api,
        player: Entity,
        cfg: &Config,
        now: u64,
        elapsed: u64,
    ) -> Result<()> {
        let origin = vec3(native!(api, COORDS, player, 0i32)?);
        let mut forward = vec3(native!(api, FORWARD, player)?);
        if forward.x.hypot(forward.y) < 0.01 {
            let angle = f32::from_bits(native!(api, HEADING, player)?[0] as u32);
            forward.x = -angle.sin();
            forward.y = angle.cos();
        }
        for entry in &mut self.reacted {
            if entry.kind == Reaction::Cower
                && now.saturating_sub(entry.at) > 3500
                && valid(api, entry.ped)?
                && !yes(native!(api, DEAD, entry.ped)?)
            {
                native!(api, CLEAR, entry.ped, 1i32, 0i32)?;
                native!(api, FLEE, entry.ped, player, 0i32, 0i32)?;
                entry.kind = Reaction::HitFlee;
                entry.at = now;
            }
        }
        let lucia = persistent_ped(api, 0xD058819F)?;
        let jason = persistent_ped(api, 0x072B3FF4)?;
        let player_group = native!(api, GROUP, player)?[0] as u32;
        for ped in nearby(api, player, origin)? {
            let target = vec3(native!(api, COORDS, ped, 0i32)?);
            let dist = (target.x - origin.x).hypot(target.y - origin.y);
            let seated = in_vehicle(api, ped)?;
            let hit = direct_hit(origin, forward, target, seated);
            let mut index = self.reacted.iter().position(|r| r.ped == ped);
            if index.is_some_and(|i| {
                matches!(
                    self.reacted[i].kind,
                    Reaction::HitFlee | Reaction::Cower | Reaction::Fight
                )
            }) {
                continue;
            }
            if !hit && dist > 2.0 && !yes(native!(api, LOS, ped, player, 1i32, 0i32)?) {
                continue;
            }
            let group = native!(api, GROUP, ped)?[0] as u32;
            if (lucia.valid() && lucia == ped)
                || (jason.valid() && jason == ped)
                || (player_group != 0 && group == player_group)
            {
                if index.is_none() && (hit || (dist <= 6.5 && elapsed >= 600)) {
                    if !seated {
                        native!(api, TURN, ped, player, 5000i32, 0i32, 0i32, 0i32)?;
                    }
                    self.reacted.push(Reacted {
                        ped,
                        kind: Reaction::Companion,
                        at: now,
                        blocked: false,
                    });
                }
                continue;
            }
            let cop = group == joaat("COP")
                || native!(api, DEFAULT_GROUP, ped)?[0] as u32 == joaat("COP");
            let chance = roll(ped);
            if hit {
                if index.is_none() {
                    self.reacted.push(Reacted {
                        ped,
                        kind: Reaction::HitFlee,
                        at: now,
                        blocked: false,
                    });
                    index = Some(self.reacted.len() - 1);
                }
                let i = index.expect("reaction was inserted");
                self.reacted[i].at = now;
                let scenario = !seated && using_scenario(api, ped)?;
                native!(api, BLOCK, ped, 1i32)?;
                self.reacted[i].blocked = true;
                native!(api, KEEP, ped, 1i32)?;
                if scenario {
                    native!(api, IMMEDIATE_EXIT, ped)?;
                    native!(api, CLEAR_NOW, ped, 1i32, 0i32)?;
                } else {
                    native!(api, CLEAR, ped, 1i32, 0i32)?;
                }
                if cop {
                    if cfg.wanted {
                        native!(api, WANTED, player, 2i32)?;
                    }
                    native!(api, COMBAT, ped, player, 0i32, 0i32, 0i32, 0i32)?;
                    self.reacted[i].kind = Reaction::Fight;
                } else {
                    let male = yes(native!(api, MALE, ped)?);
                    let fight = if seated {
                        35
                    } else if male {
                        55
                    } else {
                        20
                    };
                    if chance < fight {
                        native!(api, COMBAT, ped, player, 0i32, 0i32, 0i32, 0i32)?;
                        self.reacted[i].kind = Reaction::Fight;
                    } else if !seated && chance < fight + 20 {
                        native!(api, COWER, ped, 4500i32, player, 0i32)?;
                        self.reacted[i].kind = Reaction::Cower;
                    } else {
                        native!(api, FLEE, ped, player, 0i32, 0i32)?;
                        self.reacted[i].kind = Reaction::HitFlee;
                    }
                }
            } else if index.is_none() && !seated && elapsed >= 600 && dist <= 9.0 {
                if cop && dist <= 5.5 {
                    if cfg.wanted {
                        native!(api, WANTED, player, 1i32)?;
                    }
                    native!(api, TURN, ped, player, 5000i32, 0i32, 0i32, 0i32)?;
                    self.reacted.push(Reacted {
                        ped,
                        kind: Reaction::Witness,
                        at: now,
                        blocked: false,
                    });
                } else {
                    native!(api, BLOCK, ped, 1i32)?;
                    self.reacted.push(Reacted {
                        ped,
                        kind: Reaction::Witness,
                        at: now,
                        blocked: true,
                    });
                    let i = self.reacted.len() - 1;
                    if chance < 70 {
                        native!(api, KEEP, ped, 1i32)?;
                        native!(api, CLEAR, ped, 1i32, 0i32)?;
                        if chance < 35 {
                            let heading = (target.x - origin.x).atan2(origin.y - target.y);
                            let scenario = if chance < 22 {
                                0xF7356024u32
                            } else {
                                0x8DCC66ADu32
                            };
                            native!(
                                api,
                                AT_POSITION,
                                ped,
                                scenario,
                                target,
                                heading,
                                -1i32,
                                0i32,
                                1i32,
                                0i32,
                                -1.0f32,
                                0i32
                            )?;
                            self.reacted[i].kind = Reaction::Scenario;
                        } else {
                            native!(api, FLEE, ped, player, 0i32, 0i32)?;
                            self.reacted[i].kind = Reaction::Flee;
                        }
                    } else {
                        native!(api, TURN, ped, player, 6000i32, 0i32, 0i32, 0i32)?;
                    }
                }
            }
        }
        Ok(())
    }

    pub fn tick(&mut self, api: Api, cfg: &Config, input: Input, now: u64) -> Result<()> {
        let player = ent(native!(api, PLAYER)?);
        if !valid(api, player)? {
            if self.active {
                self.cleanup(api)?;
            }
            self.active = false;
            self.exiting = false;
            return Ok(());
        }
        if input.cancel && self.active {
            native!(api, CLEAR, player, 1i32, 0i32)?;
            self.cleanup(api)?;
            self.active = false;
            self.exiting = false;
        } else if self.active
            && !self.exiting
            && cfg.walk
            && now.saturating_sub(self.started) >= 1200
            && input.walk
        {
            native!(api, NORMAL_EXIT, player)?;
            self.exit_started = now;
            self.exiting = true;
        }
        if cfg.hold
            && self.active
            && !self.exiting
            && now.saturating_sub(self.started) >= 400
            && !input.held
        {
            native!(api, NORMAL_EXIT, player)?;
            self.exit_started = now;
            self.exiting = true;
        }
        if input.pressed {
            if self.active {
                if !cfg.hold && now.saturating_sub(self.started) >= 400 {
                    if !self.exiting {
                        native!(api, NORMAL_EXIT, player)?;
                        self.exit_started = now;
                        self.exiting = true;
                    } else {
                        native!(api, CLEAR, player, 1i32, 0i32)?;
                        self.cleanup(api)?;
                        self.active = false;
                        self.exiting = false;
                    }
                }
            } else if allowed(api, player, cfg)? && can_start(api, player)? {
                self.reacted.clear();
                self.fallback_checked = cfg.anywhere;
                start(api, player, cfg.anywhere)?;
                self.started = now;
                self.last_scan = 0;
                self.active = true;
                self.exiting = false;
            }
        }
        if !self.active {
            return Ok(());
        }
        if yes(native!(api, DEAD, player)?)
            || in_vehicle(api, player)?
            || yes(native!(api, RAGDOLL, player)?)
            || yes(native!(api, SWIMMING, player)?)
            || yes(native!(api, FALLING, player)?)
        {
            self.cleanup(api)?;
            self.active = false;
            self.exiting = false;
        } else if self.exiting {
            let in_scenario = using_scenario(api, player)?;
            if !in_scenario || now.saturating_sub(self.exit_started) > 1800 {
                if in_scenario {
                    native!(api, CLEAR, player, 1i32, 0i32)?;
                }
                self.cleanup(api)?;
                self.active = false;
                self.exiting = false;
            }
        } else {
            let elapsed = now.saturating_sub(self.started);
            if !self.fallback_checked && elapsed >= 650 {
                self.fallback_checked = true;
                if !using_scenario(api, player)? {
                    start(api, player, true)?;
                    self.started = now;
                }
            }
            if elapsed > 3500 && !using_scenario(api, player)? {
                self.cleanup(api)?;
                self.active = false;
            } else if cfg.reactions && now.saturating_sub(self.last_scan) >= 250 {
                self.last_scan = now;
                self.react(api, player, cfg, now, elapsed)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::abi::{NativeCtx, StrView};
    use std::ffi::c_void;
    #[test]
    fn geometry_boundaries() {
        let p = Vec3::default();
        let f = Vec3 { y: 1.0, ..p };
        assert!(direct_hit(p, f, Vec3 { y: 2.6, ..p }, false));
        assert!(!direct_hit(p, f, Vec3 { y: 2.61, ..p }, false));
        assert!(direct_hit(p, f, Vec3 { y: 3.2, ..p }, true));
        assert!(!direct_hit(p, f, Vec3 { y: -1.0, ..p }, false));
        assert!(!direct_hit(
            p,
            f,
            Vec3 {
                y: 1.0,
                z: 1.81,
                ..p
            },
            false
        ));
    }
    #[test]
    fn two_cell_encoding() {
        let mut v = Vec::new();
        Entity { a: 10, b: 20 }.append(&mut v);
        Vec3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            w: 0.0,
        }
        .append(&mut v);
        assert_eq!(&v[..2], &[10, 20]);
        let decoded = vec3([v[2], v[3], 0, 0]);
        assert_eq!((decoded.x, decoded.y, decoded.z), (1.0, 2.0, 3.0));
    }
    #[test]
    fn copy_nearby_script_array() {
        let mut words = [0u64; 9];
        words[1] = 2 | (32u64 << 32);
        words[2] = 16;
        words[5..9].copy_from_slice(&[11, 12, 21, 22]);
        let items = memory::copy_array(words.as_ptr() as usize).unwrap();
        assert_eq!(
            items,
            vec![Entity { a: 11, b: 12 }, Entity { a: 21, b: 22 }]
        );
        words[2] = 8;
        assert!(memory::copy_array(words.as_ptr() as usize).is_none());
        assert!(memory::copy_array(0).is_none());
    }
    #[derive(Default)]
    struct Mock {
        calls: Vec<(u64, Vec<u64>)>,
        scenario: bool,
        fail: u64,
    }
    unsafe extern "C" fn log(_: *mut c_void, _: i32, _: StrView) {}
    unsafe extern "C" fn query(_: *mut c_void, _: StrView, out: *mut i32) -> i32 {
        unsafe { *out = 1 };
        0
    }
    unsafe extern "C" fn invoke(ctx: *mut c_void, hash: u64, call: *mut NativeCtx) -> i32 {
        let m = unsafe { &mut *(ctx as *mut Mock) };
        let c = unsafe { &mut *call };
        m.calls
            .push((hash, c.args[..c.arg_count as usize].to_vec()));
        if hash == m.fail {
            return 7;
        }
        c.return_count = 2;
        match hash {
            PLAYER => {
                c.returns[0] = 123;
                c.returns[1] = 456;
            }
            EXISTS | MALE => c.returns[0] = 1,
            USING_SCENARIO => c.returns[0] = m.scenario as u64,
            IN_PLACE | AT_POSITION => m.scenario = true,
            NORMAL_EXIT => m.scenario = false,
            _ => {}
        }
        0
    }
    fn api(mock: &mut Mock) -> Api {
        Api {
            ctx: mock as *mut Mock as usize,
            log,
            invoke,
            query,
        }
    }
    #[test]
    fn toggle_scenario_and_graceful_exit() {
        let mut m = Mock::default();
        let a = api(&mut m);
        let cfg = Config {
            reactions: false,
            ..Config::default()
        };
        let mut state = State::default();
        state
            .tick(
                a,
                &cfg,
                Input {
                    pressed: true,
                    held: true,
                    ..Input::default()
                },
                100,
            )
            .unwrap();
        assert!(state.active);
        let args = &m
            .calls
            .iter()
            .find(|(hash, _)| *hash == IN_PLACE)
            .unwrap()
            .1;
        assert_eq!(&args[..4], &[123, 456, 0xA1FE7ED0, 0xffff_ffff]);
        state
            .tick(
                a,
                &cfg,
                Input {
                    pressed: true,
                    ..Input::default()
                },
                600,
            )
            .unwrap();
        assert!(!state.active);
        assert!(m.calls.iter().any(|(hash, _)| *hash == NORMAL_EXIT));
    }
    #[test]
    fn native_failure_is_propagated() {
        let mut m = Mock {
            fail: PLAYER,
            ..Mock::default()
        };
        let error = State::default()
            .tick(api(&mut m), &Config::default(), Input::default(), 0)
            .unwrap_err();
        assert!(error.contains("status 7"));
    }
    #[test]
    fn rejected_in_place_falls_back_to_position() {
        let mut m = Mock::default();
        let a = api(&mut m);
        let cfg = Config {
            reactions: false,
            ..Config::default()
        };
        let mut state = State::default();
        state
            .tick(
                a,
                &cfg,
                Input {
                    pressed: true,
                    held: true,
                    ..Input::default()
                },
                100,
            )
            .unwrap();
        m.scenario = false;
        state
            .tick(
                a,
                &cfg,
                Input {
                    held: true,
                    ..Input::default()
                },
                750,
            )
            .unwrap();
        assert!(state.active);
        assert!(m.calls.iter().any(|(hash, _)| *hash == AT_POSITION));
    }
}
