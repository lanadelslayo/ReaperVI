#![allow(dead_code)]
//! Binary-verified GTA VI 1.0.2.1 native wrappers (cross-checked against
//! `VISE/plugins/vise-menu/src/natives.hpp` and `profiles/natives.1.0.2.1.json`).

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use crate::vise_abi::{HostPtr, ViseNativeCtxV1};

pub type Entity = [u64; 2];

#[inline]
pub fn handle_valid(h: Entity) -> bool {
    h[0] != 0 || h[1] != 0
}

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
pub struct AlignedVec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
pub struct AlignedHandle {
    pub lo: u64,
    pub hi: u64,
}

pub mod hash {
    pub const PLAYER_PED_ID: u64 = 0x6471_F11F_F69D_8A77;
    pub const DOES_ENTITY_EXIST: u64 = 0xD1F0_E988_2BD4_2914;
    pub const GET_ENTITY_COORDS: u64 = 0x6C66_0BB2_5792_A0F9;
    pub const GET_ENTITY_HEADING: u64 = 0x91D0_AAF8_3DCF_226A;
    pub const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
    pub const GET_ENTITY_POPULATION_TYPE: u64 = 0x4928_47A4_521D_779D;
    pub const SET_ENTITY_COORDS_NO_OFFSET: u64 = 0x53E2_5C7A_DC65_CCAE;
    pub const SET_ENTITY_ROTATION: u64 = 0x0121_BBE1_6337_CEB2;
    pub const SET_ENTITY_COLLISION: u64 = 0xF6BA_C473_0990_7DF6;
    pub const SET_ENTITY_FLAG_SUPPRESS_SHADOW: u64 = 0x022B_4668_21EE_9130;
    pub const SET_ENTITY_COMPLETELY_DISABLE_COL: u64 = 0xB7EC_78A5_1FA7_F137;
    pub const FREEZE_ENTITY_POSITION: u64 = 0x294E_68AB_8261_0485;
    pub const SET_ENTITY_VISIBLE: u64 = 0x37B2_7ED0_E86B_4B03;
    pub const SET_ENTITY_VISIBLE_REAL: u64 = 0x7CD0_27BC_1586_0A21;
    pub const SET_ENTITY_ALPHA: u64 = 0xE261_8458_F208_96D4;
    pub const RESET_ENTITY_ALPHA: u64 = 0xB886_2654_8BB4_610B;
    pub const SET_ENTITY_LOD_DIST: u64 = 0x5837_8840_A04B_F80F;
    pub const SET_ENTITY_AS_MISSION_ENTITY: u64 = 0xF7D1_A791_23E6_3D77;

    pub const ATTACH_ENTITY_TO_ENTITY: u64 = 0x54F8_6920_9464_42C7;
    pub const PROCESS_ENTITY_ATTACHMENTS: u64 = 0xB318_4092_7210_04CE;

    pub const GET_PED_NEARBY_VEHICLES: u64 = 0x05DE_F27D_3007_9634;
    pub const GET_PED_NEARBY_PEDS: u64 = 0x8173_B594_DC07_0A03;

    pub const REQUEST_NAMED_PTFX_ASSET: u64 = 0x43F2_B170_0D4D_CAC4;
    pub const HAS_NAMED_PTFX_ASSET_LOADED: u64 = 0x6EC7_0A29_9A44_8D0D;
    pub const USE_PARTICLE_FX_ASSET: u64 = 0x3DCB_22ED_5EF2_4F80;
    pub const START_PTFX_LOOPED_AT_COORD: u64 = 0x98DF_1D7A_C33C_D18C;
    pub const TRIGGER_PTFX_AT_COORD: u64 = 0xAEF2_62DA_D70A_4BA1;
    pub const SET_PARTICLE_FX_LOOPED_OFFSETS: u64 = 0x36B0_17C4_2C5B_56A0;
    pub const SET_PARTICLE_FX_LOOPED_EVOLUTION: u64 = 0x4F05_327F_C98B_0C76;
    pub const SET_PARTICLE_FX_LOOPED_FAR_CLIP_DIST: u64 = 0x25F5_2855_64FB_2B8E;
    pub const STOP_PARTICLE_FX_LOOPED: u64 = 0xF774_ECC4_DD68_F0C5;

    pub const CREATE_ITEMSET: u64 = 0xCCDF_F9A5_5E50_E9F7;
    pub const DESTROY_ITEMSET: u64 = 0xEFAB_646D_8ED4_3960;
    pub const GET_INDEXED_ITEM_IN_ITEMSET: u64 = 0xF054_89ED_D8A5_D1D3;
    pub const GET_ITEMSET_SIZE: u64 = 0x539F_E756_AA0D_1C8A;
    pub const GET_ENTITIES_NEAR_POINT: u64 = 0xF9AC_E1E1_A64A_83B4;
    pub const GET_PED_FROM_INDEXED_ITEM: u64 = 0xBF98_232B_C004_EAAC;
    pub const GET_VEHICLE_FROM_INDEXED_ITEM: u64 = 0xE8C8_E64C_1A87_3751;
    pub const GET_CLOCK_HOURS: u64 = 0x3D4E_6E66_37D3_0DF7;
    pub const GET_CLOCK_MINUTES: u64 = 0x47DC_2440_B1E9_DDCE;
    pub const GET_MODEL_DIMENSIONS: u64 = 0x2FAB_5818_2347_222A;
    pub const EXPLODE_VEHICLE: u64 = 0x13A8_9628_8A23_1261;
    pub const APPLY_DAMAGE_TO_PED: u64 = 0x29C0_E72B_968E_A831;
    pub const REQUEST_RAGDOLL_FOR_PED: u64 = 0x54B6_2956_7F80_CD9A;
    pub const IS_PED_IN_ANY_VEHICLE: u64 = 0xE2DA_35F4_6685_4298;
    pub const GET_VEHICLE_PED_IS_IN: u64 = 0xE5D1_5782_9F6B_52FE;
    pub const IS_THIS_MODEL_A_BIKE: u64 = 0xDEDA_3388_8CCE_42E0;
    pub const IS_THIS_MODEL_A_BICYCLE: u64 = 0xD7CA_5AE9_D45F_5198;
    pub const IS_THIS_MODEL_A_QUADBIKE: u64 = 0xEAFC_EB0E_8164_EABF;
    pub const GET_ENTITY_HEALTH: u64 = 0x158C_3F08_7DC9_7878;
    pub const GET_ENTITY_MAX_HEALTH: u64 = 0x92E8_F3C3_EA28_A89F;
    pub const GET_ENTITY_PROOFS: u64 = 0x05EF_7715_930F_2528;
    pub const SET_ENTITY_PROOFS: u64 = 0x9076_F447_0511_F663;

    pub const DELETE_OBJECT: u64 = 0x78DD_3D9C_6CE6_EBD9;
    pub const DELETE_PED: u64 = 0x066C_9A3A_33F1_0EBF;
    pub const SET_MODEL_AS_NO_LONGER_NEEDED: u64 = 0xD742_B065_B526_9106;
    /// VISE's own: they make one near a spot and say 1, or 0 while they are busy.
    pub const VISE_CREATE_VEHICLE: u64 = 0x5649_5345_4352_5631;
    pub const VISE_CREATE_PED: u64 = 0x5649_5345_5045_4431;
    pub const SET_PED_INTO_VEHICLE: u64 = 0x61E3_F9C2_08A4_F29D;
    pub const SET_BLOCKING_OF_NON_TEMPORARY_EVENTS: u64 = 0x9268_240B_6075_56B2;
    pub const SET_PED_FIRING_PATTERN: u64 = 0x5ED5_2756_653A_880A;
    pub const SET_CURRENT_PED_VEHICLE_WEAPON: u64 = 0x3D3C_6255_8A3A_A67C;
    pub const SET_VEHICLE_SHOOT_AT_TARGET: u64 = 0x99A4_C192_4864_1873;
    pub const GET_PROJECTILE_LAUNCHED_BY_PED: u64 = 0x45C3_1B9F_8782_A497;
    pub const SET_ENTITY_VELOCITY: u64 = 0x9169_2E90_E366_4484;
    pub const SET_VEHICLE_ENGINE_ON: u64 = 0x3465_D187_49B3_05EB;
    pub const SET_HELI_BLADES_FULL_SPEED: u64 = 0xEF04_CB32_67A6_0B06;
    pub const CONTROL_LANDING_GEAR: u64 = 0xEA90_0015_AEBA_FFA7;
    pub const GET_LANDING_GEAR_STATE: u64 = 0xE0A3_29F2_4C24_000F;
    pub const IS_VEHICLE_DRIVEABLE: u64 = 0xF09D_8C86_4792_D64E;
    pub const GET_CLOSEST_OBJECT_OF_TYPE: u64 = 0xB6C9_BC96_1EBC_05DD;

    pub const IS_MODEL_VALID: u64 = 0xF848_F103_C6D3_7271;
    pub const REQUEST_MODEL: u64 = 0x9DB9_03CF_05D7_01C5;
    pub const HAS_MODEL_LOADED: u64 = 0x622A_2E49_ED7C_4747;
    pub const SET_ENTITY_LOAD_COLLISION_FLAG: u64 = 0x12B7_F8D1_6461_1CE5;
    pub const HAS_COLLISION_LOADED_AROUND_POSITION: u64 = 0xEC63_BA54_9404_23B9;
    pub const REQUEST_COLLISION_AT_COORD: u64 = 0x9D5F_CC36_F5C8_DF0E;

    pub const GET_GAMEPLAY_CAM_COORD: u64 = 0xF467_A691_A6AC_DFDF;
    pub const GET_GAMEPLAY_CAM_ROT: u64 = 0xA7D6_A859_FDAD_2D4A;
    pub const GET_FINAL_RENDERED_CAM_COORD: u64 = 0x13D4_BE90_ACAD_1FDA;
    pub const GET_FINAL_RENDERED_CAM_FOV: u64 = 0xE1AF_7095_FB50_8868;
    pub const GET_FINAL_RENDERED_CAM_ROT: u64 = 0x7A22_D935_9FD9_7A42;
    pub const GET_SCREEN_COORD_FROM_WORLD_COORD: u64 = 0x3374_F139_34AF_2850;
    pub const SHAKE_GAMEPLAY_CAM: u64 = 0xAFAD_FAD6_264C_E4B9;

    pub const GET_GROUND_Z_AND_NORMAL: u64 = 0x9CE6_1954_D5D6_3565;
    pub const PATH_GET_APPROX_HEIGHT_FOR_POINT: u64 = 0x1275_4704_D63D_B404;
    pub const PATH_GET_APPROX_FLOOR_FOR_POINT: u64 = 0xB0D1_AE7A_CC9A_EE5C;
    pub const START_EXPENSIVE_SYNC_LOS_PROBE: u64 = 0x5CE1_AA79_C886_F927;
    pub const GET_SHAPE_TEST_RESULT: u64 = 0xAEF7_04E2_1217_5383;

    pub const ADD_EXPLOSION: u64 = 0x6256_DACF_8290_A709;
    pub const IS_EXPLOSION_IN_AREA: u64 = 0xEC5D_A52C_7C6E_45BC;
    pub const HAS_BULLET_IMPACTED_IN_AREA: u64 = 0x30BE_E7EB_3EAC_1A43;
    pub const IS_WEAPON_LAUNCHER: u64 = 0xC6F4_7CEF_4B19_3234;
    pub const DRAW_LIGHT_WITH_RANGE: u64 = 0xF206_D80B_2D26_1FB3;

    pub const SET_CURR_WEATHER_STATE: u64 = 0x5E21_92A2_05C1_C357;
    pub const SET_WEATHER_TYPE_FROZEN: u64 = 0x247E_EB50_28B5_3208;
    pub const GET_CURR_WEATHER_STATE: u64 = 0xCBD0_EB0D_F539_864D;
    pub const IS_WEATHER_TYPE_FROZEN: u64 = 0x538F_38AD_956F_1774;
    pub const GET_FORCED_WEATHER: u64 = 0x0A2C_87B3_22A9_F541;
    pub const FORCE_LIGHTNING_FLASH: u64 = 0xAEF0_5F7F_C962_4A4D;
    pub const FORCE_LIGHTNING_STRIKE_AT_COORDS: u64 = 0x2E86_A683_986B_CAC8;

    pub const BLIP_ADD_FOR_COORDS: u64 = 0x0969_2FFD_AAB2_62AC;
    pub const SET_BLIP_COORDS: u64 = 0x1DC2_B631_B009_8B0A;
    pub const BLIP_OVERRIDE_COLOUR: u64 = 0xB812_2E32_2D15_FD34;
    pub const REMOVE_BLIP: u64 = 0xB855_5AB5_0D3C_3625;

    /// VISE's own: reads the flag `SET_MISSION_FLAG` sets.
    pub const IS_MISSION_ACTIVE: u64 = 0x5649_5345_5354_4F02;
    pub const IS_CUTSCENE_PLAYING: u64 = 0x5729_0336_25ED_A6F2;
    pub const IS_SCREEN_FADED_OUT: u64 = 0x20D0_07B8_0AB8_D37F;
    pub const IS_SCREEN_FADED_IN: u64 = 0x0430_B50D_C806_5BD9;
    pub const IS_ENTITY_DEAD: u64 = 0x18AF_B445_82A4_E077;
    pub const IS_ENTITY_ON_FIRE: u64 = 0x31DA_83C1_E428_3C8E;
    pub const GET_PED_CAUSE_OF_DEATH: u64 = 0x4D2D_23A6_E900_1BD5;
    pub const GET_INTERIOR_FROM_ENTITY: u64 = 0xA89B_909E_4BE8_9767;
}

/// A native's name, for the timing report.
pub fn name_of(h: u64) -> &'static str {
    match h {
        hash::PLAYER_PED_ID => "PLAYER_PED_ID",
        hash::DOES_ENTITY_EXIST => "DOES_ENTITY_EXIST",
        hash::GET_ENTITY_COORDS => "GET_ENTITY_COORDS",
        hash::GET_ENTITY_HEADING => "GET_ENTITY_HEADING",
        hash::GET_ENTITY_MODEL => "GET_ENTITY_MODEL",
        hash::GET_ENTITY_POPULATION_TYPE => "GET_ENTITY_POPULATION_TYPE",
        hash::SET_ENTITY_COORDS_NO_OFFSET => "SET_ENTITY_COORDS_NO_OFFSET",
        hash::SET_ENTITY_ROTATION => "SET_ENTITY_ROTATION",
        hash::SET_ENTITY_COLLISION => "SET_ENTITY_COLLISION",
        hash::SET_ENTITY_COMPLETELY_DISABLE_COL => "SET_ENTITY_COMPLETELY_DISABLE_COL",
        hash::FREEZE_ENTITY_POSITION => "FREEZE_ENTITY_POSITION",
        hash::SET_ENTITY_VISIBLE => "SET_ENTITY_VISIBLE",
        hash::SET_ENTITY_VISIBLE_REAL => "SET_ENTITY_VISIBLE_REAL",
        hash::SET_ENTITY_ALPHA => "SET_ENTITY_ALPHA",
        hash::RESET_ENTITY_ALPHA => "RESET_ENTITY_ALPHA",
        hash::SET_ENTITY_LOD_DIST => "SET_ENTITY_LOD_DIST",
        hash::SET_ENTITY_AS_MISSION_ENTITY => "SET_ENTITY_AS_MISSION_ENTITY",
        hash::ATTACH_ENTITY_TO_ENTITY => "ATTACH_ENTITY_TO_ENTITY",
        hash::PROCESS_ENTITY_ATTACHMENTS => "PROCESS_ENTITY_ATTACHMENTS",
        hash::GET_PED_NEARBY_VEHICLES => "GET_PED_NEARBY_VEHICLES",
        hash::GET_PED_NEARBY_PEDS => "GET_PED_NEARBY_PEDS",
        hash::DELETE_OBJECT => "DELETE_OBJECT",
        hash::DELETE_PED => "DELETE_PED",
        hash::SET_MODEL_AS_NO_LONGER_NEEDED => "SET_MODEL_AS_NO_LONGER_NEEDED",
        hash::VISE_CREATE_VEHICLE => "VISE_CREATE_VEHICLE",
        hash::VISE_CREATE_PED => "VISE_CREATE_PED",
        hash::SET_PED_INTO_VEHICLE => "SET_PED_INTO_VEHICLE",
        hash::SET_BLOCKING_OF_NON_TEMPORARY_EVENTS => "SET_BLOCKING_OF_NON_TEMPORARY_EVENTS",
        hash::SET_PED_FIRING_PATTERN => "SET_PED_FIRING_PATTERN",
        hash::SET_CURRENT_PED_VEHICLE_WEAPON => "SET_CURRENT_PED_VEHICLE_WEAPON",
        hash::SET_VEHICLE_SHOOT_AT_TARGET => "SET_VEHICLE_SHOOT_AT_TARGET",
        hash::GET_PROJECTILE_LAUNCHED_BY_PED => "GET_PROJECTILE_LAUNCHED_BY_PED",
        hash::SET_ENTITY_VELOCITY => "SET_ENTITY_VELOCITY",
        hash::SET_VEHICLE_ENGINE_ON => "SET_VEHICLE_ENGINE_ON",
        hash::SET_HELI_BLADES_FULL_SPEED => "SET_HELI_BLADES_FULL_SPEED",
        hash::CONTROL_LANDING_GEAR => "CONTROL_LANDING_GEAR",
        hash::GET_LANDING_GEAR_STATE => "GET_LANDING_GEAR_STATE",
        hash::IS_VEHICLE_DRIVEABLE => "IS_VEHICLE_DRIVEABLE",
        hash::GET_CLOSEST_OBJECT_OF_TYPE => "GET_CLOSEST_OBJECT_OF_TYPE",
        hash::IS_MODEL_VALID => "IS_MODEL_VALID",
        hash::REQUEST_MODEL => "REQUEST_MODEL",
        hash::HAS_MODEL_LOADED => "HAS_MODEL_LOADED",
        hash::SET_ENTITY_LOAD_COLLISION_FLAG => "SET_ENTITY_LOAD_COLLISION_FLAG",
        hash::HAS_COLLISION_LOADED_AROUND_POSITION => "HAS_COLLISION_LOADED_AROUND_POSITION",
        hash::REQUEST_COLLISION_AT_COORD => "REQUEST_COLLISION_AT_COORD",
        hash::GET_GAMEPLAY_CAM_COORD => "GET_GAMEPLAY_CAM_COORD",
        hash::GET_GAMEPLAY_CAM_ROT => "GET_GAMEPLAY_CAM_ROT",
        hash::GET_FINAL_RENDERED_CAM_COORD => "GET_FINAL_RENDERED_CAM_COORD",
        hash::GET_FINAL_RENDERED_CAM_FOV => "GET_FINAL_RENDERED_CAM_FOV",
        hash::GET_FINAL_RENDERED_CAM_ROT => "GET_FINAL_RENDERED_CAM_ROT",
        hash::GET_SCREEN_COORD_FROM_WORLD_COORD => "GET_SCREEN_COORD_FROM_WORLD_COORD",
        hash::SHAKE_GAMEPLAY_CAM => "SHAKE_GAMEPLAY_CAM",
        hash::GET_GROUND_Z_AND_NORMAL => "GET_GROUND_Z_AND_NORMAL",
        hash::PATH_GET_APPROX_HEIGHT_FOR_POINT => "PATH_GET_APPROX_HEIGHT_FOR_POINT",
        hash::PATH_GET_APPROX_FLOOR_FOR_POINT => "PATH_GET_APPROX_FLOOR_FOR_POINT",
        hash::START_EXPENSIVE_SYNC_LOS_PROBE => "START_EXPENSIVE_SYNC_LOS_PROBE",
        hash::GET_SHAPE_TEST_RESULT => "GET_SHAPE_TEST_RESULT",
        hash::ADD_EXPLOSION => "ADD_EXPLOSION",
        hash::IS_EXPLOSION_IN_AREA => "IS_EXPLOSION_IN_AREA",
        hash::HAS_BULLET_IMPACTED_IN_AREA => "HAS_BULLET_IMPACTED_IN_AREA",
        hash::IS_WEAPON_LAUNCHER => "IS_WEAPON_LAUNCHER",
        hash::DRAW_LIGHT_WITH_RANGE => "DRAW_LIGHT_WITH_RANGE",
        hash::SET_CURR_WEATHER_STATE => "SET_CURR_WEATHER_STATE",
        hash::SET_WEATHER_TYPE_FROZEN => "SET_WEATHER_TYPE_FROZEN",
        hash::GET_CURR_WEATHER_STATE => "GET_CURR_WEATHER_STATE",
        hash::IS_WEATHER_TYPE_FROZEN => "IS_WEATHER_TYPE_FROZEN",
        hash::GET_FORCED_WEATHER => "GET_FORCED_WEATHER",
        hash::FORCE_LIGHTNING_FLASH => "FORCE_LIGHTNING_FLASH",
        hash::FORCE_LIGHTNING_STRIKE_AT_COORDS => "FORCE_LIGHTNING_STRIKE_AT_COORDS",
        hash::BLIP_ADD_FOR_COORDS => "BLIP_ADD_FOR_COORDS",
        hash::SET_BLIP_COORDS => "SET_BLIP_COORDS",
        hash::BLIP_OVERRIDE_COLOUR => "BLIP_OVERRIDE_COLOUR",
        hash::REMOVE_BLIP => "REMOVE_BLIP",
        hash::IS_MISSION_ACTIVE => "IS_MISSION_ACTIVE",
        hash::IS_CUTSCENE_PLAYING => "IS_CUTSCENE_PLAYING",
        hash::IS_SCREEN_FADED_OUT => "IS_SCREEN_FADED_OUT",
        hash::IS_SCREEN_FADED_IN => "IS_SCREEN_FADED_IN",
        hash::IS_ENTITY_DEAD => "IS_ENTITY_DEAD",
        hash::GET_INTERIOR_FROM_ENTITY => "GET_INTERIOR_FROM_ENTITY",
        _ => "other",
    }
}

pub const fn joaat32(s: &str) -> u32 {
    let bytes = s.as_bytes();
    let mut h: u32 = 0;
    let mut i = 0;
    while i < bytes.len() {
        let mut c = bytes[i];
        if c >= b'A' && c <= b'Z' {
            c += b'a' - b'A';
        }
        h = h.wrapping_add(c as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h = h.wrapping_add(h << 15);
    h
}

pub const SHAKE_JOLT: u32 = joaat32("JOLT_SHAKE");
pub const BLIP_STYLE_DEBUG_PINK: u32 = 0x9A7F_B0BF;
pub const COLOR_RED: u32 = 0x333F_C632;

pub fn player_ped_id(host: HostPtr) -> Option<Entity> {
    let mut c = ViseNativeCtxV1::new();
    if host.call_native(hash::PLAYER_PED_ID, &mut c) {
        let h = c.ret_handle();
        if handle_valid(h) { return Some(h); }
    }
    None
}

pub fn does_entity_exist(host: HostPtr, e: Entity) -> bool {
    if !handle_valid(e) { return false; }
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    host.call_native(hash::DOES_ENTITY_EXIST, &mut c) && c.ret_bool()
}

/// What the player is in the middle of. `None`: the game (or VISE) couldn't say.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scene {
    pub mission: Option<bool>,
    pub cutscene: Option<bool>,
    /// The picture is all black, or all there.
    pub faded_out: Option<bool>,
    pub faded_in: Option<bool>,
    pub dead: Option<bool>,
    pub indoors: Option<bool>,
}

pub fn scene(host: HostPtr, ped: Entity) -> Scene {
    let ask = |h: u64| {
        let mut c = ViseNativeCtxV1::new();
        host.call_native(h, &mut c).then(|| c.ret_bool())
    };
    let of_ped = |h: u64| {
        let mut c = ViseNativeCtxV1::new();
        c.push_handle(ped);
        host.call_native(h, &mut c).then_some(c)
    };
    Scene {
        mission: ask(hash::IS_MISSION_ACTIVE),
        cutscene: ask(hash::IS_CUTSCENE_PLAYING),
        faded_out: ask(hash::IS_SCREEN_FADED_OUT),
        faded_in: ask(hash::IS_SCREEN_FADED_IN),
        dead: of_ped(hash::IS_ENTITY_DEAD).map(|c| c.ret_bool()),
        indoors: of_ped(hash::GET_INTERIOR_FROM_ENTITY).map(|c| c.returns[0] as u32 != 0),
    }
}

pub fn get_entity_coords(host: HostPtr, e: Entity) -> Option<[f32; 3]> {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_bool(true);
    if host.call_native(hash::GET_ENTITY_COORDS, &mut c) {
        let v = c.ret_vec3();
        if v[0].is_finite() && v[1].is_finite() && v[2].is_finite() {
            return Some(v);
        }
    }
    None
}

pub fn get_entity_heading(host: HostPtr, e: Entity) -> f32 {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    if host.call_native(hash::GET_ENTITY_HEADING, &mut c) {
        let v = c.ret_f32();
        if v.is_finite() { return v; }
    }
    0.0
}

pub fn get_entity_model(host: HostPtr, e: Entity) -> u64 {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    if host.call_native(hash::GET_ENTITY_MODEL, &mut c) { c.returns[0] } else { 0 }
}

/// Whether it was made for a mod. What the game puts in the streets by itself is of type 6 (seen 2026-12-25).
pub fn made_to_order(host: HostPtr, e: Entity) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    host.call_native(hash::GET_ENTITY_POPULATION_TYPE, &mut c) && c.ret_i32() == 8
}

pub fn is_model_valid(host: HostPtr, model: u64) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_u64(model);
    host.call_native(hash::IS_MODEL_VALID, &mut c) && c.ret_bool()
}

pub fn request_model(host: HostPtr, model: u64) {
    let mut c = ViseNativeCtxV1::new();
    c.push_u64(model);
    let _ = host.call_native(hash::REQUEST_MODEL, &mut c);
}

pub fn has_model_loaded(host: HostPtr, model: u64) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_u64(model);
    host.call_native(hash::HAS_MODEL_LOADED, &mut c) && c.ret_bool()
}

pub fn vise_create_object(host: HostPtr, create_obj_hash: u64, model: u64, pos: [f32; 3]) -> i32 {
    if !finite3(pos, "vise_create_object") { return 0; }
    let mut c = ViseNativeCtxV1::new();
    c.push_u64(model);
    c.push_vec3(pos);
    c.push_bool(false);
    if host.call_native(create_obj_hash, &mut c) { c.ret_i32() } else { 0 }
}

pub fn get_closest_object_of_type(host: HostPtr, pos: [f32; 3], radius: f32, model: u64, mission: bool) -> Option<Entity> {
    let mut c = ViseNativeCtxV1::new();
    c.push_vec3(pos);
    c.push_f32(radius);
    c.push_u64(model);
    c.push_u64(0); // mandatory unread padding cell
    c.push_bool(mission);
    if host.call_native(hash::GET_CLOSEST_OBJECT_OF_TYPE, &mut c) {
        let h = c.ret_handle();
        if handle_valid(h) { return Some(h); }
    }
    None
}

/// Max entities copied out of one nearby list (the game caps the list at 32).
pub const NEARBY_MAX: usize = 32;

/// Copies the RAGE 9 managed script array that `GET_PED_NEARBY_PEDS` / `GET_PED_NEARBY_VEHICLES`
/// wrote into `out_cell`. Layout per VISE `vise-menu` `scan_managed_entity_array` (Kerosene) and
/// `docs/re-deep/entity-lifecycle-1.0.2.1.md`: 16-byte entity references from `+0x28`; the count is
/// the u64 at `+0x10` (vise-menu) or the u32 at `+0x08` when `+0x10` holds the element size 0x10
/// (VISE doc). The array is reclaimed at the next wait, so it is copied here in the same tick.
/// Every read goes through `ReadProcessMemory` (`object_spawn::safe_read`), so a bad pointer
/// yields an empty list instead of a fault. Returns the count read and the raw header for logging.
fn read_nearby_array(out_cell: u64, out: &mut [Entity; NEARBY_MAX]) -> (usize, [u64; 3]) {
    use crate::object_spawn::safe_read;
    let arr = out_cell as usize;
    if arr < 0x10000 || arr % 8 != 0 {
        return (0, [0; 3]);
    }
    let Some(header) = safe_read::<[u64; 3]>(arr + 0x08) else { return (0, [0; 3]) };
    let raw = header; // +0x08, +0x10, +0x18
    let count = if header[1] == 0x10 {
        (header[0] & 0xFFFF_FFFF) as usize
    } else {
        header[1] as usize
    };
    if count > 64 {
        return (0, raw);
    }
    let mut n = 0usize;
    for i in 0..count.min(NEARBY_MAX) {
        let Some(pair) = safe_read::<[u64; 2]>(arr + 0x28 + i * 16) else { break };
        if handle_valid(pair) {
            out[n] = pair;
            n += 1;
        }
    }
    (n, raw)
}

/// `PED::GET_PED_NEARBY_VEHICLES` (`ped, &out`): vehicles within about 50-66 m of a real player
/// (none around other peds). Replaces `GET_CLOSEST_VEHICLE`, which faulted at `image+0x4AAD563`
/// (null read) during beam explosions on 2026-12-20.
pub fn get_ped_nearby_vehicles(host: HostPtr, ped: Entity, out: &mut [Entity; NEARBY_MAX]) -> (usize, [u64; 3]) {
    let mut cell = AlignedHandle::default();
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(ped);
    c.push_u64((&mut cell as *mut AlignedHandle) as usize as u64);
    if !host.call_native(hash::GET_PED_NEARBY_VEHICLES, &mut c) {
        return (0, [0; 3]);
    }
    read_nearby_array(cell.lo, out)
}

/// `PED::GET_PED_NEARBY_PEDS` (`ped, &out, -1`): peds within about 50-66 m of a real player.
pub fn get_ped_nearby_peds(host: HostPtr, ped: Entity, out: &mut [Entity; NEARBY_MAX]) -> (usize, [u64; 3]) {
    let mut cell = AlignedHandle::default();
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(ped);
    c.push_u64((&mut cell as *mut AlignedHandle) as usize as u64);
    c.push_i32(-1);
    if !host.call_native(hash::GET_PED_NEARBY_PEDS, &mut c) {
        return (0, [0; 3]);
    }
    read_nearby_array(cell.lo, out)
}

/// What `entities_near` looks for.
pub const NEAR_PEDS: i32 = 1;
pub const NEAR_VEHICLES: i32 = 2;

/// The people or vehicles within `radius` m of `pos`, wherever the player is: `_GET_ENTITIES_NEAR_POINT` puts
/// them in an item set, which holds 256.
pub fn entities_near(host: HostPtr, pos: [f32; 3], radius: f32, kind: i32) -> Vec<Entity> {
    if !finite3(pos, "entities_near") {
        return Vec::new();
    }
    let int = |h: u64, args: &[i32]| {
        let mut c = ViseNativeCtxV1::new();
        args.iter().for_each(|&a| c.push_i32(a));
        if host.call_native(h, &mut c) { c.ret_i32() } else { 0 }
    };
    let set = int(hash::CREATE_ITEMSET, &[1]);
    if set == 0 {
        return Vec::new();
    }
    let mut c = ViseNativeCtxV1::new();
    c.push_vec3(pos);
    c.push_f32(radius);
    c.push_i32(set);
    c.push_i32(kind);
    let mut out = Vec::new();
    if host.call_native(hash::GET_ENTITIES_NEAR_POINT, &mut c) {
        let n = int(hash::GET_ITEMSET_SIZE, &[set]).clamp(0, 256);
        let to_entity = if kind == NEAR_PEDS { hash::GET_PED_FROM_INDEXED_ITEM } else { hash::GET_VEHICLE_FROM_INDEXED_ITEM };
        for i in 0..n {
            let item = int(hash::GET_INDEXED_ITEM_IN_ITEMSET, &[i, set]);
            let mut c = ViseNativeCtxV1::new();
            c.push_i32(item);
            if item != 0 && host.call_native(to_entity, &mut c) && handle_valid(c.ret_handle()) {
                out.push(c.ret_handle());
            }
        }
    }
    let _ = int(hash::DESTROY_ITEMSET, &[set]);
    out
}

/// The time of day (6.5: half past six in the morning).
pub fn hour(host: HostPtr) -> Option<f32> {
    let of = |what: u64| {
        let mut c = ViseNativeCtxV1::new();
        host.call_native(what, &mut c).then(|| c.ret_i32() as f32)
    };
    Some(of(hash::GET_CLOCK_HOURS)? + of(hash::GET_CLOCK_MINUTES)? / 60.0)
}

/// A model's length, width and height (m).
pub fn model_size(host: HostPtr, model: u64) -> Option<[f32; 3]> {
    let (mut lo, mut hi) = (AlignedVec3::default(), AlignedVec3::default());
    let mut c = ViseNativeCtxV1::new();
    c.push_u64(model);
    c.push_u64((&mut lo as *mut AlignedVec3) as usize as u64);
    c.push_u64((&mut hi as *mut AlignedVec3) as usize as u64);
    if model == 0 || !host.call_native(hash::GET_MODEL_DIMENSIONS, &mut c) {
        return None;
    }
    let s = [hi.y - lo.y, hi.x - lo.x, hi.z - lo.z];
    s.iter().all(|v| v.is_finite() && *v > 0.01).then_some(s)
}

pub fn explode_vehicle(host: HostPtr, e: Entity) {
    // (A helicopter or plane that goes up under a Reaper's foot isn't an attack on it)
    if let Some(at) = get_entity_coords(host, e) {
        crate::fight::ours_aircraft(at);
        crate::harm::blast(host, at, "a crushed vehicle blew up");
    }
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_bool(true);
    c.push_bool(false);
    c.push_handle([0, 0]);
    let _ = host.call_native(hash::EXPLODE_VEHICLE, &mut c);
}

/// Far more damage than anybody has health.
pub fn kill_ped(host: HostPtr, e: Entity) {
    hurt_ped(host, e, 10_000);
}

/// Takes this much health. It leaves those alone who can't be hurt, such as the player with a trainer's god
/// mode on.
pub fn hurt_ped(host: HostPtr, e: Entity, health: i32) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_i32(health);
    c.push_i32(0);
    c.push_handle([0, 0]);
    c.push_bool(false);
    c.push_u32(0);
    let _ = host.call_native(hash::APPLY_DAMAGE_TO_PED, &mut c);
}

/// How somebody is thrown to the ground (the SDK's `RagdollParams`, read from the game's code).
#[repr(C, align(8))]
struct RagdollParams {
    kind: u32,
    least_ms: i32,
    most_ms: i32,
    mode: i32,
    _a: [u8; 0x40],
    bone: u32,
    _b: [u8; 0x1C],
    source: [u64; 2],
}
const _: () = assert!(std::mem::size_of::<RagdollParams>() == 0x80);

/// Knocks somebody off their feet, or off a bike.
///
/// "relax" lets the body go limp. ("script" waits for a mission's script to say what the body should do.)
pub fn knock_over(host: HostPtr, e: Entity) -> bool {
    if !handle_valid(e) { return false; }
    let p = RagdollParams { kind: joaat32("relax"), least_ms: 900, most_ms: 2200, mode: 0, _a: [0; 0x40], bone: 0, _b: [0; 0x1C], source: [0; 2] };
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_u64(&raw const p as u64);
    host.call_native(hash::REQUEST_RAGDOLL_FOR_PED, &mut c) && c.ret_bool()
}

fn ask_i32(host: HostPtr, h: u64, e: Entity) -> i32 {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    if host.call_native(h, &mut c) { c.returns[0] as i32 } else { 0 }
}

pub fn health(host: HostPtr, e: Entity) -> i32 {
    ask_i32(host, hash::GET_ENTITY_HEALTH, e)
}

pub fn max_health(host: HostPtr, e: Entity) -> i32 {
    ask_i32(host, hash::GET_ENTITY_MAX_HEALTH, e)
}

/// What nobody can hurt somebody with, a bit for each: 1 bullets, 2 fire, 4 explosions, 16 blows.
pub fn entity_proofs(host: HostPtr, e: Entity) -> u32 {
    ask_i32(host, hash::GET_ENTITY_PROOFS, e) as u32
}

pub fn set_entity_proofs(host: HostPtr, e: Entity, proofs: u32) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_u32(proofs);
    c.push_bool(false);
    let _ = host.call_native(hash::SET_ENTITY_PROOFS, &mut c);
}

pub fn in_vehicle(host: HostPtr, ped: Entity) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(ped);
    c.push_bool(false);
    c.push_bool(false);
    c.push_bool(false);
    host.call_native(hash::IS_PED_IN_ANY_VEHICLE, &mut c) && c.ret_bool()
}

/// On a motorbike, a bicycle, a quad or an electric scooter: in the open, though the game counts it as in a
/// vehicle. (Its own IS_PED_ON_ANY_BIKE says no to somebody riding a scooter, seen in game on 2026-12-27, so the
/// vehicle's model is asked.)
pub fn on_bike(host: HostPtr, ped: Entity) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(ped);
    c.push_bool(false);
    if !host.call_native(hash::GET_VEHICLE_PED_IS_IN, &mut c) {
        return false;
    }
    let vehicle = c.ret_handle();
    if !handle_valid(vehicle) {
        return false;
    }
    let model = get_entity_model(host, vehicle);
    [hash::IS_THIS_MODEL_A_BIKE, hash::IS_THIS_MODEL_A_BICYCLE, hash::IS_THIS_MODEL_A_QUADBIKE].iter().any(|&h| {
        let mut c = ViseNativeCtxV1::new();
        c.push_u64(model);
        host.call_native(h, &mut c) && c.ret_bool()
    })
}

pub fn delete_object(host: HostPtr, e: Entity) {
    by_reference(host, hash::DELETE_OBJECT, e);
}

/// The natives that take away what a handle stands for want its address, and clear it.
fn by_reference(host: HostPtr, h: u64, e: Entity) {
    if !handle_valid(e) { return; }
    let mut aligned = AlignedHandle { lo: e[0], hi: e[1] };
    let mut c = ViseNativeCtxV1::new();
    c.push_u64((&mut aligned as *mut AlignedHandle) as usize as u64);
    let _ = host.call_native(h, &mut c);
}

pub fn delete_ped(host: HostPtr, e: Entity) {
    by_reference(host, hash::DELETE_PED, e);
}

pub fn done_with_model(host: HostPtr, model: u64) {
    let mut c = ViseNativeCtxV1::new();
    c.push_u64(model);
    let _ = host.call_native(hash::SET_MODEL_AS_NO_LONGER_NEEDED, &mut c);
}

/// Asks VISE for a vehicle or a person. True once it has taken that on; the new one is then to be looked for at
/// `pos`.
pub fn vise_create(host: HostPtr, person: bool, model: u64, pos: [f32; 3], heading: f32) -> bool {
    if !finite3(pos, "vise_create") { return false; }
    let mut c = ViseNativeCtxV1::new();
    c.push_u64(model);
    c.push_vec3(pos);
    c.push_f32(heading);
    host.call_native(if person { hash::VISE_CREATE_PED } else { hash::VISE_CREATE_VEHICLE }, &mut c) && c.ret_i32() == 1
}

/// Puts `ped` into `seat` of `heli` (-1: at the controls), to stay there whatever goes on, and starts it.
pub fn seat_pilot(host: HostPtr, ped: Entity, heli: Entity, seat: i32) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(ped);
    c.push_handle(heli);
    c.push_i32(seat);
    let _ = host.call_native(hash::SET_PED_INTO_VEHICLE, &mut c);
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(ped);
    c.push_bool(true);
    let _ = host.call_native(hash::SET_BLOCKING_OF_NON_TEMPORARY_EVENTS, &mut c);
    rotors_on(host, heli);
}

/// The LAZER's missiles, as the game names weapons.
const JET_MISSILE: u32 = 0x750A_50D2;

/// A pilot's hand on the missiles of a LAZER. Without a firing pattern the game crashes at the first order to a pilot
/// the mod made (2026-12-29).
pub fn arm_pilot(host: HostPtr, ped: Entity) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(ped);
    c.push_u32(0);
    let _ = host.call_native(hash::SET_PED_FIRING_PATTERN, &mut c);
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(ped);
    c.push_u32(JET_MISSILE);
    let _ = host.call_native(hash::SET_CURRENT_PED_VEHICLE_WEAPON, &mut c);
}

/// Has a pilot who was armed let one go at `target`, which is at `at`. They fire once each time they are told to, but
/// not in every frame.
pub fn pilot_fires(host: HostPtr, ped: Entity, target: Entity, at: [f32; 3]) {
    if !finite3(at, "pilot_fires") { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(ped);
    c.push_handle(target);
    c.push_vec3(at);
    c.push_bool(false);
    c.push_bool(false);
    let _ = host.call_native(hash::SET_VEHICLE_SHOOT_AT_TARGET, &mut c);
}

/// What somebody has just fired. The game says so for a moment only.
pub fn just_fired_by(host: HostPtr, ped: Entity) -> Option<Entity> {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(ped);
    let told = host.call_native(hash::GET_PROJECTILE_LAUNCHED_BY_PED, &mut c);
    Some(c.ret_handle()).filter(|e| told && handle_valid(*e))
}

pub fn set_entity_velocity(host: HostPtr, e: Entity, vel: [f32; 3]) {
    if !finite3(vel, "set_entity_velocity") { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_vec3(vel);
    let _ = host.call_native(hash::SET_ENTITY_VELOCITY, &mut c);
}

/// A helicopter's engine running and its rotors at full speed.
pub fn rotors_on(host: HostPtr, heli: Entity) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(heli);
    c.push_bool(true);
    c.push_bool(true);
    c.push_bool(false);
    let _ = host.call_native(hash::SET_VEHICLE_ENGINE_ON, &mut c);
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(heli);
    let _ = host.call_native(hash::SET_HELI_BLADES_FULL_SPEED, &mut c);
}

/// Whether a plane's wheels are in.
pub fn is_gear_up(host: HostPtr, plane: Entity) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(plane);
    host.call_native(hash::GET_LANDING_GEAR_STATE, &mut c) && c.ret_i32() == 3
}

/// A plane's wheels in, at once. The game does it with the plane's next step, and forgets it if the plane was only just
/// made or manned: see to it that it was done (`is_gear_up`).
pub fn gear_up(host: HostPtr, plane: Entity) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(plane);
    c.push_i32(3);
    let _ = host.call_native(hash::CONTROL_LANDING_GEAR, &mut c);
}

pub fn is_entity_dead(host: HostPtr, e: Entity) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    host.call_native(hash::IS_ENTITY_DEAD, &mut c) && c.ret_bool()
}

pub fn is_on_fire(host: HostPtr, e: Entity) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    host.call_native(hash::IS_ENTITY_ON_FIRE, &mut c) && c.ret_bool()
}

/// The game's name for what killed somebody, as a hash.
pub fn cause_of_death(host: HostPtr, ped: Entity) -> u32 {
    ask_i32(host, hash::GET_PED_CAUSE_OF_DEATH, ped) as u32
}

pub fn is_vehicle_driveable(host: HostPtr, e: Entity) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_bool(false);
    c.push_bool(false);
    !host.call_native(hash::IS_VEHICLE_DRIVEABLE, &mut c) || c.ret_bool()
}

/// Non-finite numbers are never handed to the game: a NaN position or rotation on an entity can crash
/// its renderer. The first few are logged with the call they were meant for (added 2026-12-22 after a
/// crash in the NVIDIA driver, from the game's render code, about when the Destroyer first fired).
fn finite3(v: [f32; 3], what: &str) -> bool {
    if v.iter().all(|x| x.is_finite()) {
        return true;
    }
    static LOGGED: AtomicU32 = AtomicU32::new(0);
    if LOGGED.fetch_add(1, Ordering::Relaxed) < 12 {
        crate::log::warn(&format!("natives: refused {what} with non-finite {v:?}"));
    }
    false
}

pub fn set_entity_as_mission_entity(host: HostPtr, e: Entity) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_bool(true);
    c.push_bool(true);
    let _ = host.call_native(hash::SET_ENTITY_AS_MISSION_ENTITY, &mut c);
}

pub fn set_entity_coords_no_offset(host: HostPtr, e: Entity, pos: [f32; 3]) {
    if !finite3(pos, "set_entity_coords_no_offset") { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_vec3(pos);
    c.push_bool(false);
    c.push_bool(false);
    c.push_bool(false);
    c.push_f32(0.0);
    let _ = host.call_native(hash::SET_ENTITY_COORDS_NO_OFFSET, &mut c);
}

/// Rotation is in RADIANS in GTA VI 1.0.2.1 (order 2 = ZXY/YXZ standard).
pub fn set_entity_rotation_rad(host: HostPtr, e: Entity, rot: [f32; 3]) {
    if !finite3(rot, "set_entity_rotation") { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_vec3(rot);
    c.push_i32(2);
    c.push_bool(true);
    let _ = host.call_native(hash::SET_ENTITY_ROTATION, &mut c);
}

/// Attaches `e` to `to` at `offset` (in `to`'s frame), turned the same way. `solid` keeps its collision.
/// 14 argument cells, turn in radians (VISE `docs/re-deep/wardrobe-ped-models-1.0.2.1.md`).
pub fn attach_entity(host: HostPtr, e: Entity, to: Entity, offset: [f32; 3], solid: bool) {
    if !finite3(offset, "attach_entity") { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_handle(to);
    c.push_i32(-1); // no bone: the entity itself
    c.push_vec3(offset);
    c.push_vec3([0.0; 3]);
    c.push_bool(false);
    c.push_bool(false); // soft pin
    c.push_bool(solid);
    c.push_bool(false); // ped
    c.push_i32(2);
    let _ = host.call_native(hash::ATTACH_ENTITY_TO_ENTITY, &mut c);
}

/// Moves everything attached to `e` to where it belongs now, rather than when the game next gets to it.
pub fn process_attachments(host: HostPtr, e: Entity) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    let _ = host.call_native(hash::PROCESS_ENTITY_ATTACHMENTS, &mut c);
}

/// Whether a ray between two points meets `e`, looking through whatever else it meets first.
pub fn ray_meets(host: HostPtr, from: [f32; 3], to: [f32; 3], e: Entity) -> bool {
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.01);
    let (mut t, mut skip) = (0.0f32, [0u64; 2]);
    for _ in 0..40 {
        let at = [from[0] + d[0] * t / len, from[1] + d[1] * t / len, from[2] + d[2] * t / len];
        let Some((p, hit)) = probe_once(host, at, to, MASK_WORLD, skip) else { return false };
        if hit == e {
            return true;
        }
        t = (((p[0] - from[0]) * d[0] + (p[1] - from[1]) * d[1] + (p[2] - from[2]) * d[2]) / len).max(t) + 0.05;
        skip = hit;
        if t >= len {
            return false;
        }
    }
    false
}

pub fn freeze_entity_position(host: HostPtr, e: Entity, frozen: bool) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_bool(frozen);
    let _ = host.call_native(hash::FREEZE_ENTITY_POSITION, &mut c);
}

/// Light throws no shadow.
pub fn cast_no_shadow(host: HostPtr, e: Entity) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_bool(true);
    let _ = host.call_native(hash::SET_ENTITY_FLAG_SUPPRESS_SHADOW, &mut c);
}

pub fn disable_entity_collision(host: HostPtr, e: Entity) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_bool(false);
    c.push_bool(false);
    c.push_bool(false);
    let _ = host.call_native(hash::SET_ENTITY_COLLISION, &mut c);
    let mut c2 = ViseNativeCtxV1::new();
    c2.push_handle(e);
    c2.push_bool(false);
    c2.push_bool(false);
    let _ = host.call_native(hash::SET_ENTITY_COMPLETELY_DISABLE_COL, &mut c2);
}

/// How opaque it is drawn: 255 is solid, less leaves gaps in it that blur into see-through.
pub fn set_entity_alpha(host: HostPtr, e: Entity, alpha: i32) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_i32(alpha);
    c.push_bool(false);
    let _ = host.call_native(hash::SET_ENTITY_ALPHA, &mut c);
}

/// Safe GTA VI 1.0.2.1 visibility toggle (matching VISE `set_entity_visibility_safe`):
/// hides via `SET_ENTITY_ALPHA(0)` so component visibility flags stay intact, and restores
/// via `RESET_ENTITY_ALPHA` + `SET_ENTITY_VISIBLE(true)` + `SET_ENTITY_VISIBLE_REAL(true, true)`.
pub fn set_entity_visible(host: HostPtr, e: Entity, visible: bool) {
    if !visible {
        set_entity_alpha(host, e, 0);
    } else {
        let mut c0 = ViseNativeCtxV1::new();
        c0.push_handle(e);
        let _ = host.call_native(hash::RESET_ENTITY_ALPHA, &mut c0);

        let mut c1 = ViseNativeCtxV1::new();
        c1.push_handle(e);
        c1.push_bool(true);
        let _ = host.call_native(hash::SET_ENTITY_VISIBLE, &mut c1);

        let mut c2 = ViseNativeCtxV1::new();
        c2.push_handle(e);
        c2.push_bool(true);
        c2.push_bool(true);
        let _ = host.call_native(hash::SET_ENTITY_VISIBLE_REAL, &mut c2);
    }
}

pub fn set_entity_lod_dist(host: HostPtr, e: Entity, dist: i32) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_i32(dist);
    let _ = host.call_native(hash::SET_ENTITY_LOD_DIST, &mut c);
}

pub fn request_collision_at_coord(host: HostPtr, pos: [f32; 3]) {
    let mut c = ViseNativeCtxV1::new();
    c.push_vec3(pos);
    let _ = host.call_native(hash::REQUEST_COLLISION_AT_COORD, &mut c);
}

/// Asks the game to keep map collision loaded around an entity.
pub fn set_entity_load_collision(host: HostPtr, e: Entity, on: bool) {
    let mut c = ViseNativeCtxV1::new();
    c.push_handle(e);
    c.push_bool(on);
    let _ = host.call_native(hash::SET_ENTITY_LOAD_COLLISION_FLAG, &mut c);
}

pub fn has_collision_loaded_around(host: HostPtr, pos: [f32; 3]) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_vec3(pos);
    host.call_native(hash::HAS_COLLISION_LOADED_AROUND_POSITION, &mut c) && c.ret_bool()
}

/// The game keeps a table of the whole map's heights, loaded or not: for each square of this many metres,
/// its highest and lowest point (in steps of 2.77 m, rounded outwards). Measured 2026-12-24 against the
/// real collision at 2,444 points round Bayfront: the street is `STREET_UP_M` over the lowest point, the
/// seabed `BED_UP_M`, and a roof `ROOF_DOWN_M` under the highest (medians). A bridge's road is `DECK_DOWN_M`
/// under it (0.6-2.1 m at four spots, 2026-12-24).
pub const HEIGHT_CELL_M: f32 = 8.0;
const STREET_UP_M: f32 = 2.1;
const BED_UP_M: f32 = 1.0;
const ROOF_DOWN_M: f32 = 3.4;
const DECK_DOWN_M: f32 = 1.2;
/// A roof no higher than this over the street still counts as ground.
const LOW_ROOF_M: f32 = 10.0;

/// The highest and lowest point of the map's square at (x, y).
pub fn height_cell(host: HostPtr, x: f32, y: f32) -> Option<[f32; 2]> {
    let ask = |h: u64| {
        let mut c = ViseNativeCtxV1::new();
        c.push_f32(x);
        c.push_f32(y);
        host.call_native(h, &mut c).then(|| c.ret_f32()).filter(|z| z.is_finite() && *z > -80.0 && *z < 1200.0)
    };
    let high = ask(hash::PATH_GET_APPROX_HEIGHT_FOR_POINT)?;
    Some([high, ask(hash::PATH_GET_APPROX_FLOOR_FOR_POINT).unwrap_or(high).min(high)])
}

/// What is known of the map's squares, as they are asked for: the square's numbers, and that. The map
/// doesn't change, and a sight line crosses up to 200 squares. A square shares its place with those 1024 away.
struct Squares<T>(Vec<([i32; 2], T)>);

/// Their highest and lowest points.
static CELLS: Mutex<Squares<[f32; 2]>> = Mutex::new(Squares::new());

/// Like `height_cell`, remembering what it was told.
pub fn known_cell(host: HostPtr, x: f32, y: f32) -> Option<[f32; 2]> {
    CELLS.lock().unwrap_or_else(|p| p.into_inner()).at(x, y, || height_cell(host, x, y))
}

impl<T: Copy + Default> Squares<T> {
    const SIDE: i32 = 1024;

    const fn new() -> Self {
        Self(Vec::new())
    }

    /// The square at (x, y), by `ask` the first time. One that has no answer yet is asked again.
    fn at(&mut self, x: f32, y: f32, ask: impl FnOnce() -> Option<T>) -> Option<T> {
        if self.0.is_empty() {
            self.0 = vec![([i32::MIN; 2], T::default()); (Self::SIDE * Self::SIDE) as usize];
        }
        let sq = [(x / HEIGHT_CELL_M).floor() as i32, (y / HEIGHT_CELL_M).floor() as i32];
        let kept = &mut self.0[(sq[0].rem_euclid(Self::SIDE) + sq[1].rem_euclid(Self::SIDE) * Self::SIDE) as usize];
        if kept.0 != sq {
            *kept = (sq, ask()?);
        }
        Some(kept.1)
    }
}

/// Nothing on the map is higher (m).
pub const TALLEST_M: f32 = 330.0;

/// Whether something as high as `z` stands at (x, y), going by the squares' tops. A square counts as high
/// even if a building only covers a corner of it, so the outermost squares of one are taken as half
/// covered: its edge is then within 4 m, and as often too near as too far out.
fn stands_at(x: f32, y: f32, z: f32, top: &mut dyn FnMut(f32, f32) -> Option<f32>) -> bool {
    const M: f32 = HEIGHT_CELL_M;
    // The tops are rounded up, by `ROOF_DOWN_M` on the whole and at most twice that
    let mut high = |x: f32, y: f32| top(x, y).is_some_and(|t| t - 2.0 * ROOF_DOWN_M > z);
    if !high(x, y) {
        return false;
    }
    let mut share = |x: f32, y: f32| {
        if !high(x, y) {
            0.0
        } else if high(x - M, y) && high(x + M, y) && high(x, y - M) && high(x, y + M) {
            1.0
        } else {
            0.5
        }
    };
    // Between the middles of the four squares nearest
    let (i, j) = ((x / M - 0.5).floor(), (y / M - 0.5).floor());
    let (u, v) = (x / M - 0.5 - i, y / M - 0.5 - j);
    let mut at = |a: f32, b: f32| share((i + a + 0.5) * M, (j + b + 0.5) * M);
    let near = at(0.0, 0.0) * (1.0 - u) + at(1.0, 0.0) * u;
    let far = at(0.0, 1.0) * (1.0 - u) + at(1.0, 1.0) * u;
    near * (1.0 - v) + far * v > 0.48
}

/// The first spot between two points where something stands in the way, by the squares' tops, leaving out
/// those where `solid` (a ray meets what stands there) and the squares the points themselves are in.
fn first_over_line(from: [f32; 3], to: [f32; 3], mut top: impl FnMut(f32, f32) -> Option<f32>, mut solid: impl FnMut([f32; 3]) -> bool) -> Option<[f32; 3]> {
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = d[0].hypot(d[1]);
    let (step, clear) = (HEIGHT_CELL_M * 0.5, HEIGHT_CELL_M * 1.5);
    (0..((len - 2.0 * clear) / step).max(0.0) as usize)
        .map(|i| (clear + i as f32 * step) / len)
        .map(|t| [from[0] + d[0] * t, from[1] + d[1] * t, from[2] + d[2] * t])
        .find(|&p| p[2] < TALLEST_M && stands_at(p[0], p[1], p[2], &mut top) && !solid(p))
}

/// Whether a building or hill hides `to` from `from` where the map isn't loaded, so that no ray meets it: the
/// game only loads what is solid within some 200 m of the player. By the tops of the map's squares.
fn hidden_by_far_map(host: HostPtr, from: [f32; 3], to: [f32; 3]) -> bool {
    let top = |x: f32, y: f32| known_cell(host, x, y).map(|c| c[0]);
    first_over_line(from, to, top, |p| has_collision_loaded_around(host, p)).is_some()
}

/// What stands at a spot of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// The level of the ground there (the seabed in water).
    pub street: f32,
    /// The top of whatever stands on it: a roof, a bridge, or the ground itself.
    pub top: f32,
}

/// The street and the top of what stands on it at (x, y).
pub fn surface(host: HostPtr, x: f32, y: f32, hint_z: f32) -> Surface {
    let cell = height_cell(host, x, y);
    // From over the highest point there: the first thing hit is the top. (Not GET_GROUND_Z: it can't be
    // told to look through a Reaper's own solid foot.)
    let from = cell.map_or(hint_z + 25.0, |c| c[0] + 14.0);
    let hit = probe_mask(host, [x, y, from], [x, y, -80.0], MASK_WORLD, [0, 0]).map(|h| h[2]);
    settle(cell, hit, hint_z, || {
        let mut least = f32::MAX;
        for (i, j) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let c = height_cell(host, x + i as f32 * HEIGHT_CELL_M, y + j as f32 * HEIGHT_CELL_M);
            least = least.min(c.map_or(f32::MAX, |c| c[0]));
        }
        least
    })
}

/// `hit`: the top the map's collision gives there. It is only loaded near the player; without it the
/// table has to do. `around`: the least of the highest points of the eight squares round this one. A
/// wall's own square is as high as its roof all over, though half of it is street, so a roof only
/// counts where the squares round it are high too.
fn settle(cell: Option<[f32; 2]>, hit: Option<f32>, hint_z: f32, around: impl FnOnce() -> f32) -> Surface {
    let Some([high, low]) = cell else {
        let z = hit.unwrap_or(hint_z);
        return Surface { street: z, top: z };
    };
    let bed = low < -2.0;
    if high < 4.0 && bed {
        // Open water: its surface is the highest point, and feet go to the bed (15 m down looks right)
        let z = hit.unwrap_or((low + BED_UP_M).max(-15.0));
        return Surface { street: z, top: z };
    }
    let street = low + if bed { BED_UP_M } else { STREET_UP_M };
    let top = hit.unwrap_or_else(|| if high - low < 3.0 { street } else { (high.min(around()) - ROOF_DOWN_M).max(street) });
    Surface { street: if top - street < 2.0 { top } else { street }, top }
}

/// Something over water with open water this near (squares) on both sides of it is a bridge.
const DECK_HALF: i32 = 5;

/// The deck of a bridge over water in square `at`, if there is one. `cell`: a square's highest and lowest point.
fn deck_of(at: [i32; 2], cell: &mut dyn FnMut([i32; 2]) -> Option<[f32; 2]>) -> Option<f32> {
    let [high, low] = cell(at)?;
    if high < 4.0 || low >= -2.0 {
        return None;
    }
    let mut water = |d: [i32; 2]| (1..=DECK_HALF).any(|n| cell([at[0] + d[0] * n, at[1] + d[1] * n]).is_some_and(|c| c[0] < 4.0 && c[1] < -2.0));
    [[1, 0], [0, 1], [1, 1], [1, -1]].iter().any(|d| water(*d) && water([-d[0], -d[1]])).then_some(high - DECK_DOWN_M)
}

/// The deck of a bridge within `r` of (x, y): the middle one of its squares' heights (a pylon or a lamp
/// stands out over it). Not of a post or a buoy, a square or two.
fn deck_within(x: f32, y: f32, r: f32, cell: &mut dyn FnMut([i32; 2]) -> Option<[f32; 2]>) -> Option<f32> {
    const M: f32 = HEIGHT_CELL_M;
    let sq = |v: f32| (v / M).floor() as i32;
    let mut decks = Vec::new();
    for i in sq(x - r)..=sq(x + r) {
        for j in sq(y - r)..=sq(y + r) {
            // Its nearest point
            let off = |v: f32, i: i32| (v - v.clamp(i as f32 * M, (i + 1) as f32 * M)).abs();
            if off(x, i).hypot(off(y, j)) <= r {
                decks.extend(deck_of([i, j], cell));
            }
        }
    }
    decks.sort_by(f32::total_cmp);
    (decks.len() >= 3).then(|| decks[decks.len() / 2])
}

/// The deck of a bridge over water within `r` of (x, y), loaded or not.
pub fn deck_under(host: HostPtr, x: f32, y: f32, r: f32) -> Option<f32> {
    let mid = |i: i32| (i as f32 + 0.5) * HEIGHT_CELL_M;
    deck_within(x, y, r, &mut |c| known_cell(host, mid(c[0]), mid(c[1])))
}

/// What `surface` and `deck_under` say where no map is loaded, by a table of the squares' heights.
#[cfg(test)]
pub fn by_table(x: f32, y: f32, r: f32, cell: &mut dyn FnMut([i32; 2]) -> Option<[f32; 2]>) -> (Surface, Option<f32>) {
    let [i, j] = [x, y].map(|v| (v / HEIGHT_CELL_M).floor() as i32);
    let mut least = f32::MAX;
    for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
        least = least.min(cell([i + a, j + b]).map_or(f32::MAX, |c| c[0]));
    }
    (settle(cell([i, j]), None, 0.0, || least), deck_within(x, y, r, cell))
}

/// The ground at (x, y): the street, or a low roof on it.
pub fn get_ground_z(host: HostPtr, x: f32, y: f32, hint_z: f32) -> f32 {
    let s = surface(host, x, y, hint_z);
    if s.top - s.street <= LOW_ROOF_M { s.top } else { s.street }
}

/// How far along `from` to `to` (m) the map first rises over that line, where its collision isn't loaded.
/// Looks every `step` metres.
pub fn tall_ahead(host: HostPtr, from: [f32; 3], to: [f32; 3], step: f32) -> Option<f32> {
    let d = [to[0] - from[0], to[1] - from[1]];
    let len = d[0].hypot(d[1]);
    (1..=(len / step) as usize).map(|i| i as f32 * step).find(|t| {
        let (x, y) = (from[0] + d[0] * t / len, from[1] + d[1] * t / len);
        height_cell(host, x, y).is_some_and(|c| c[0] > from[2]) && !has_collision_loaded_around(host, [x, y, from[2]])
    })
}

/// Every solid part of every Reaper that is out. The game files them under "map" (mask 1), like
/// buildings, so no mask leaves them out: probes compare the entity they hit with this list.
static OWN_PARTS: Mutex<Vec<Entity>> = Mutex::new(Vec::new());

pub fn add_own_part(e: Entity) {
    OWN_PARTS.lock().unwrap_or_else(|p| p.into_inner()).push(e);
}

pub fn remove_own_part(e: Entity) {
    OWN_PARTS.lock().unwrap_or_else(|p| p.into_inner()).retain(|&o| o != e);
}

fn is_own_part(e: Entity) -> bool {
    handle_valid(e) && OWN_PARTS.lock().unwrap_or_else(|p| p.into_inner()).contains(&e)
}

/// The map: terrain and buildings (and the Reapers' parts, which `probe_mask` passes through).
pub const MASK_WORLD: i32 = 1;
/// The map, vehicles, peds and ragdolls.
const MASK_SIGHT: i32 = 1 | 2 | 4 | 8;

/// First thing between two points, other than loose objects and Reapers.
pub fn probe_los(host: HostPtr, from: [f32; 3], to: [f32; 3], ignore: Entity) -> Option<[f32; 3]> {
    probe_mask(host, from, to, MASK_SIGHT, ignore)
}

/// First thing in `mask` between two points. A hit on a Reaper's own part doesn't count: the probe
/// goes on from just past it, in growing steps while it is still inside that part.
pub fn probe_mask(host: HostPtr, from: [f32; 3], to: [f32; 3], mask: i32, ignore: Entity) -> Option<[f32; 3]> {
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if !(len > 0.01) {
        return None;
    }
    let at = |t: f32| [from[0] + d[0] * t / len, from[1] + d[1] * t / len, from[2] + d[2] * t / len];
    // Past one of our own parts: carry on from just inside it, with that part ignored. (Restarting
    // a metre or more past it, as this used to, started the probe inside whatever the part touched:
    // a roof under a planted foot was never seen, so feet sank through roofs, 2026-12-22.)
    let mut t = 0.0f32;
    let mut skip = ignore;
    for _ in 0..24 {
        let (pos, ent) = probe_once(host, at(t), to, mask, skip)?;
        if !is_own_part(ent) {
            return Some(pos);
        }
        let hit_t = ((pos[0] - from[0]) * d[0] + (pos[1] - from[1]) * d[1] + (pos[2] - from[2]) * d[2]) / len;
        t = hit_t.max(t) + 0.05;
        skip = ent;
        if t >= len {
            return None;
        }
    }
    None
}

/// What hides the overlay's glows: the map, vehicles, peds, ragdolls, loose objects (16) and
/// foliage (256, GTA V's flag value; GTA VI's is assumed the same).
pub const MASK_OCCLUDE: i32 = 1 | 2 | 4 | 8 | 16 | 256;

/// Nothing hides `to` from `from`: neither the map nor a Reaper, except a part within `own_margin_m` of
/// `to`, the housing a projector or eye sits in.
pub fn sight_clear(host: HostPtr, from: [f32; 3], to: [f32; 3], own_margin_m: f32) -> bool {
    clear_of_big_things(host, from, to, own_margin_m) && ray_clear(host, from, to, own_margin_m)
}

/// The half of `sight_clear` that needs no ray: the Reapers' shapes, and the map where it isn't loaded.
pub fn clear_of_big_things(host: HostPtr, from: [f32; 3], to: [f32; 3], own_margin_m: f32) -> bool {
    !hidden_by_far_map(host, from, to) && !crate::shape::blocks(from, to, own_margin_m)
}

/// No wall and nothing solid between the two: people, cars and plants don't count.
pub fn no_wall_between(host: HostPtr, from: [f32; 3], to: [f32; 3]) -> bool {
    probe_mask(host, from, to, 1 | 16, [0, 0]).is_none()
}

/// The other half: what a ray meets.
pub fn ray_clear(host: HostPtr, from: [f32; 3], to: [f32; 3], own_margin_m: f32) -> bool {
    if crate::shape::ready() {
        probe_mask(host, from, to, MASK_OCCLUDE, [0, 0]).is_none()
    } else {
        sight_clear_of_boxes(host, from, to, own_margin_m)
    }
}

/// `sight_clear` without the Reapers' shapes, by the boxes the game knows. Unlike `probe_mask`, the Reapers' own parts block the view, so a
/// glow behind the hull or a claw is hidden (they used to show through it, 2026-12-22), except a part
/// hit within `own_margin_m` of `to`: the housing a projector or eye sits in.
fn sight_clear_of_boxes(host: HostPtr, from: [f32; 3], to: [f32; 3], own_margin_m: f32) -> bool {
    let d = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if !(len > 0.01) {
        return true;
    }
    let at = |t: f32| [from[0] + d[0] * t / len, from[1] + d[1] * t / len, from[2] + d[2] * t / len];
    let mut t = 0.0f32;
    let mut skip: Entity = [0, 0];
    for _ in 0..8 {
        let Some((pos, ent)) = probe_once(host, at(t), to, MASK_OCCLUDE, skip) else { return true };
        if !is_own_part(ent) {
            return false;
        }
        let near = ((pos[0] - to[0]).powi(2) + (pos[1] - to[1]).powi(2) + (pos[2] - to[2]).powi(2)).sqrt();
        if near > own_margin_m {
            return false;
        }
        let hit_t = ((pos[0] - from[0]) * d[0] + (pos[1] - from[1]) * d[1] + (pos[2] - from[2]) * d[2]) / len;
        t = hit_t.max(t) + 0.05;
        skip = ent;
        if t >= len {
            return true;
        }
    }
    true
}

fn probe_once(host: HostPtr, from: [f32; 3], to: [f32; 3], mask: i32, ignore: Entity) -> Option<([f32; 3], Entity)> {
    let mut c = ViseNativeCtxV1::new();
    c.push_vec3(from);
    c.push_vec3(to);
    c.push_i32(mask);
    c.push_handle(ignore);
    c.push_i32(7);
    if !host.call_native(hash::START_EXPENSIVE_SYNC_LOS_PROBE, &mut c) {
        return None;
    }
    let sh = c.ret_i32();
    if sh == 0 { return None; }
    let mut did_hit: i32 = 0;
    let mut hit_pos = AlignedVec3::default();
    let mut hit_norm = AlignedVec3::default();
    let mut hit_ent = AlignedHandle::default();
    let mut c2 = ViseNativeCtxV1::new();
    c2.push_i32(sh);
    c2.push_u64((&mut did_hit as *mut i32) as usize as u64);
    c2.push_u64((&mut hit_pos as *mut AlignedVec3) as usize as u64);
    c2.push_u64((&mut hit_norm as *mut AlignedVec3) as usize as u64);
    c2.push_u64((&mut hit_ent as *mut AlignedHandle) as usize as u64);
    c2.push_bool(false);
    if host.call_native(hash::GET_SHAPE_TEST_RESULT, &mut c2) && c2.ret_i32() == 2 && did_hit != 0 {
        if hit_pos.x.is_finite() && hit_pos.y.is_finite() && hit_pos.z.is_finite() {
            return Some(([hit_pos.x, hit_pos.y, hit_pos.z], [hit_ent.lo, hit_ent.hi]));
        }
    }
    None
}

pub fn add_explosion(host: HostPtr, pos: [f32; 3], exp_type: i32, scale: f32, cam_shake: f32) {
    if !finite3(pos, "add_explosion") { return; }
    crate::fight::ours(pos, exp_type);
    crate::harm::blast(host, pos, "a blast went off");
    let mut c = ViseNativeCtxV1::new();
    c.push_vec3(pos);
    c.push_i32(exp_type);
    c.push_f32(scale);
    c.push_bool(true);  // audible
    c.push_bool(false); // visible
    c.push_f32(cam_shake);
    let _ = host.call_native(hash::ADD_EXPLOSION, &mut c);
}

/// Whether an explosion of this kind (-1: any) is going on in the box.
pub fn is_explosion_in_area(host: HostPtr, exp_type: i32, lo: [f32; 3], hi: [f32; 3]) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_i32(exp_type);
    c.push_vec3(lo);
    c.push_vec3(hi);
    host.call_native(hash::IS_EXPLOSION_IN_AREA, &mut c) && c.ret_bool()
}

/// Whether anybody's bullet has hit something this near the place in this frame.
/// (The native for a box takes a pointer somewhere among its arguments: a guess at them crashed the game.)
pub fn bullet_hit_near(host: HostPtr, at: [f32; 3], radius: f32) -> bool {
    if !finite3(at, "bullet_hit_near") { return false; }
    let mut c = ViseNativeCtxV1::new();
    c.push_vec3(at);
    c.push_f32(radius);
    c.push_bool(false);
    c.push_bool(false);
    host.call_native(hash::HAS_BULLET_IMPACTED_IN_AREA, &mut c) && c.ret_bool()
}

pub fn draw_light(host: HostPtr, pos: [f32; 3], r: i32, g: i32, b: i32, range: f32, intensity: f32) {
    if !finite3(pos, "draw_light") { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_vec3(pos);
    c.push_i32(r);
    c.push_i32(g);
    c.push_i32(b);
    c.push_f32(range);
    c.push_f32(intensity);
    let _ = host.call_native(hash::DRAW_LIGHT_WITH_RANGE, &mut c);
}

pub fn shake_gameplay_cam(host: HostPtr, amp: f32) {
    if amp <= 0.01 { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_u32(SHAKE_JOLT);
    c.push_f32(amp.min(3.5));
    let _ = host.call_native(hash::SHAKE_GAMEPLAY_CAM, &mut c);
}

/// The angle the camera sees from top to bottom (rad).
pub fn get_cam_fov(host: HostPtr) -> Option<f32> {
    let mut c = ViseNativeCtxV1::new();
    if !host.call_native(hash::GET_FINAL_RENDERED_CAM_FOV, &mut c) {
        return None;
    }
    let f = c.ret_f32();
    // Whether this build gives degrees or radians, no camera sees less than 3.2 degrees or more than 180
    let f = if f > 3.2 { f.to_radians() } else { f };
    (f.is_finite() && f > 0.01 && f < 3.2).then_some(f)
}

pub fn get_gameplay_cam_coord(host: HostPtr) -> Option<[f32; 3]> {
    let mut c = ViseNativeCtxV1::new();
    if host.call_native(hash::GET_FINAL_RENDERED_CAM_COORD, &mut c) {
        let v = c.ret_vec3();
        if v[0].is_finite() && v[1].is_finite() && v[2].is_finite() { return Some(v); }
    }
    let mut c2 = ViseNativeCtxV1::new();
    if host.call_native(hash::GET_GAMEPLAY_CAM_COORD, &mut c2) {
        let v = c2.ret_vec3();
        if v[0].is_finite() && v[1].is_finite() && v[2].is_finite() { return Some(v); }
    }
    None
}

/// Projects a 3D world point to normalized `[0..1, 0..1]` screen coordinates using GTA VI's active render camera.
pub fn world_to_screen(host: HostPtr, pos: [f32; 3]) -> Option<[f32; 2]> {
    let mut sx: f32 = 0.0;
    let mut sy: f32 = 0.0;
    let mut c = ViseNativeCtxV1::new();
    c.push_vec3(pos);
    c.push_u64((&mut sx as *mut f32) as usize as u64);
    c.push_u64((&mut sy as *mut f32) as usize as u64);
    if host.call_native(hash::GET_SCREEN_COORD_FROM_WORLD_COORD, &mut c)
        && c.ret_bool()
        && sx.is_finite()
        && sy.is_finite()
    {
        return Some([sx, sy]);
    }
    None
}

/// Rotation of the camera actually rendered (scripted/free cams included), rotation order 2, in
/// **radians** on 1.0.2.1: `[pitch, roll, yaw]`.
pub fn get_final_rendered_cam_rot(host: HostPtr) -> Option<[f32; 3]> {
    let mut c = ViseNativeCtxV1::new();
    c.push_i32(2);
    if host.call_native(hash::GET_FINAL_RENDERED_CAM_ROT, &mut c) {
        let v = c.ret_vec3();
        if v[0].is_finite() && v[1].is_finite() && v[2].is_finite() { return Some(v); }
    }
    None
}

pub fn get_gameplay_cam_rot(host: HostPtr) -> Option<[f32; 3]> {
    let mut c = ViseNativeCtxV1::new();
    c.push_i32(2);
    if host.call_native(hash::GET_GAMEPLAY_CAM_ROT, &mut c) {
        let v = c.ret_vec3();
        if v[0].is_finite() && v[1].is_finite() && v[2].is_finite() { return Some(v); }
    }
    None
}

/// Verified GTA VI 1.0.2.1 `MISC::SET_CURR_WEATHER_STATE` (`u32,u32,f32,b->`): shows weather `prev`
/// blended `interp` (0..1) of the way into `next`. `freeze` stops the game's weather cycle moving it on
/// (written straight to its freeze flag).
pub fn set_weather_state(host: HostPtr, prev: u32, next: u32, interp: f32, freeze: bool) {
    let mut c = ViseNativeCtxV1::new();
    c.push_u32(prev);
    c.push_u32(next);
    c.push_f32(interp.clamp(0.0, 1.0));
    c.push_bool(freeze);
    let _ = host.call_native(hash::SET_CURR_WEATHER_STATE, &mut c);
}

/// Verified `MISC::_SET_WEATHER_TYPE_FROZEN` (`b->`).
pub fn set_weather_frozen(host: HostPtr, frozen: bool) {
    let mut c = ViseNativeCtxV1::new();
    c.push_bool(frozen);
    let _ = host.call_native(hash::SET_WEATHER_TYPE_FROZEN, &mut c);
}

/// Verified `MISC::_IS_WEATHER_TYPE_FROZEN` (`->b`, the flag `_SET_WEATHER_TYPE_FROZEN` writes).
pub fn is_weather_frozen(host: HostPtr) -> Option<bool> {
    let mut c = ViseNativeCtxV1::new();
    host.call_native(hash::IS_WEATHER_TYPE_FROZEN, &mut c).then(|| c.ret_bool())
}

/// Verified `MISC::GET_CURR_WEATHER_STATE` (`u64,u64,u64->`: Hash*, Hash*, float*): the weather on
/// show, `(prev, next, interp)`.
pub fn get_weather_state(host: HostPtr) -> Option<(u32, u32, f32)> {
    let (mut prev, mut next, mut interp) = (0u64, 0u64, 0u64);
    let mut c = ViseNativeCtxV1::new();
    c.push_u64((&mut prev as *mut u64) as usize as u64);
    c.push_u64((&mut next as *mut u64) as usize as u64);
    c.push_u64((&mut interp as *mut u64) as usize as u64);
    if !host.call_native(hash::GET_CURR_WEATHER_STATE, &mut c) {
        return None;
    }
    let f = f32::from_bits(interp as u32);
    (prev as u32 != 0 && f.is_finite()).then(|| (prev as u32, next as u32, f.clamp(0.0, 1.0)))
}

/// Verified `MISC::_GET_FORCED_WEATHER` (`u64,u64->`: Hash*, Hash*): the weather a script has
/// persisted (0 for none) and the target of an over-time change (0 for none).
pub fn get_forced_weather(host: HostPtr) -> Option<(u32, u32)> {
    let (mut persist, mut overtime) = (0u64, 0u64);
    let mut c = ViseNativeCtxV1::new();
    c.push_u64((&mut persist as *mut u64) as usize as u64);
    c.push_u64((&mut overtime as *mut u64) as usize as u64);
    host.call_native(hash::GET_FORCED_WEATHER, &mut c).then(|| (persist as u32, overtime as u32))
}

pub fn force_lightning_flash(host: HostPtr) {
    let mut c = ViseNativeCtxV1::new();
    let _ = host.call_native(hash::FORCE_LIGHTNING_FLASH, &mut c);
}

/// Verified GTA VI 1.0.2.1 (`v3 -> void`): triggers a real 3D storm lightning strike at world `pos`.
pub fn force_lightning_strike_at_coords(host: HostPtr, pos: [f32; 3]) {
    if !finite3(pos, "force_lightning_strike_at_coords") { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_vec3(pos);
    let _ = host.call_native(hash::FORCE_LIGHTNING_STRIKE_AT_COORDS, &mut c);
}

/// Asks for a dictionary of particle effects (by its hash) to be loaded.
pub fn request_ptfx(host: HostPtr, asset: u32) {
    let mut c = ViseNativeCtxV1::new();
    c.push_u32(asset);
    let _ = host.call_native(hash::REQUEST_NAMED_PTFX_ASSET, &mut c);
}

pub fn ptfx_loaded(host: HostPtr, asset: u32) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_u32(asset);
    host.call_native(hash::HAS_NAMED_PTFX_ASSET_LOADED, &mut c) && c.ret_bool()
}

/// Starts an effect of a loaded dictionary that runs until it is stopped, seen from up to 20 km (if the
/// effect itself allows it). Its number, 0 if it didn't start.
pub fn start_ptfx(host: HostPtr, asset: u32, effect: u32, pos: [f32; 3], scale: f32) -> i32 {
    start_ptfx_turned(host, asset, effect, pos, [0.0; 3], scale)
}

/// The same, turned (radians).
pub fn start_ptfx_turned(host: HostPtr, asset: u32, effect: u32, pos: [f32; 3], turn: [f32; 3], scale: f32) -> i32 {
    if !finite3(pos, "start_ptfx") || !finite3(turn, "start_ptfx turn") { return 0; }
    let mut c = ViseNativeCtxV1::new();
    c.push_u32(asset);
    if !host.call_native(hash::USE_PARTICLE_FX_ASSET, &mut c) { return 0; }
    let mut c = ViseNativeCtxV1::new();
    c.push_u32(effect);
    c.push_vec3(pos);
    c.push_vec3(turn);
    c.push_f32(scale);
    for _ in 0..4 {
        c.push_bool(false);
    }
    c.push_i32(0);
    if !host.call_native(hash::START_PTFX_LOOPED_AT_COORD, &mut c) { return 0; }
    let id = c.ret_i32();
    if id != 0 {
        let mut c = ViseNativeCtxV1::new();
        c.push_i32(id);
        c.push_f32(20_000.0);
        let _ = host.call_native(hash::SET_PARTICLE_FX_LOOPED_FAR_CLIP_DIST, &mut c);
    }
    id
}

/// Whether this weapon is a launcher.
pub fn is_launcher(host: HostPtr, weapon: u32) -> bool {
    let mut c = ViseNativeCtxV1::new();
    c.push_u32(weapon);
    weapon != 0 && host.call_native(hash::IS_WEAPON_LAUNCHER, &mut c) && c.ret_bool()
}

/// Plays an effect that ends by itself, `scale` times as big as the game has it.
pub fn trigger_ptfx(host: HostPtr, asset: u32, effect: u32, pos: [f32; 3], scale: f32) {
    if !finite3(pos, "trigger_ptfx") { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_u32(asset);
    if !host.call_native(hash::USE_PARTICLE_FX_ASSET, &mut c) { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_u32(effect);
    c.push_vec3(pos);
    c.push_vec3([0.0; 3]);
    c.push_f32(scale);
    for _ in 0..4 {
        c.push_bool(false);
    }
    c.push_i32(0);
    let _ = host.call_native(hash::TRIGGER_PTFX_AT_COORD, &mut c);
}

pub fn move_ptfx(host: HostPtr, id: i32, pos: [f32; 3]) {
    move_ptfx_turned(host, id, pos, [0.0; 3]);
}

pub fn move_ptfx_turned(host: HostPtr, id: i32, pos: [f32; 3], turn: [f32; 3]) {
    if id == 0 || !finite3(pos, "move_ptfx") || !finite3(turn, "move_ptfx turn") { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_i32(id);
    c.push_vec3(pos);
    c.push_vec3(turn);
    let _ = host.call_native(hash::SET_PARTICLE_FX_LOOPED_OFFSETS, &mut c);
}

/// Sets one of the quantities an effect changes with, such as "throttle" (its name's hash), from 0 to 1.
pub fn evolve_ptfx(host: HostPtr, id: i32, name: u32, to: f32) {
    if id == 0 { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_i32(id);
    c.push_u32(name);
    c.push_f32(to);
    let _ = host.call_native(hash::SET_PARTICLE_FX_LOOPED_EVOLUTION, &mut c);
}

/// Lets an effect run out: no more of it comes, what there is fades. (0: does nothing.)
pub fn stop_ptfx(host: HostPtr, id: i32) {
    if id == 0 { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_i32(id);
    c.push_bool(false);
    let _ = host.call_native(hash::STOP_PARTICLE_FX_LOOPED, &mut c);
}

pub fn create_reaper_blip(host: HostPtr, pos: [f32; 3]) -> i32 {
    if !finite3(pos, "create_reaper_blip") { return 0; }
    let mut c = ViseNativeCtxV1::new();
    c.push_u32(BLIP_STYLE_DEBUG_PINK);
    c.push_vec3(pos);
    if !host.call_native(hash::BLIP_ADD_FOR_COORDS, &mut c) {
        return 0;
    }
    let blip = c.ret_i32();
    if blip != 0 {
        let mut c2 = ViseNativeCtxV1::new();
        c2.push_i32(blip);
        c2.push_bool(true);
        c2.push_u32(COLOR_RED);
        let _ = host.call_native(hash::BLIP_OVERRIDE_COLOUR, &mut c2);
    }
    blip
}

pub fn move_blip(host: HostPtr, blip: i32, pos: [f32; 3]) {
    if !finite3(pos, "move_blip") { return; }
    if blip == 0 { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_i32(blip);
    c.push_vec3(pos);
    let _ = host.call_native(hash::SET_BLIP_COORDS, &mut c);
}

pub fn remove_blip(host: HostPtr, mut blip: i32) {
    if blip == 0 { return; }
    let mut c = ViseNativeCtxV1::new();
    c.push_u64((&mut blip as *mut i32) as usize as u64);
    let _ = host.call_native(hash::REMOVE_BLIP, &mut c);
}

#[cfg(test)]
mod tests {
    use super::{deck_within, first_over_line, settle, stands_at, Squares, Surface, HEIGHT_CELL_M};

    #[test]
    fn a_far_tower_hides_what_is_behind_it() {
        // Streets at 5 m, and one tower of 120 m on two squares by two, 400 m out
        let tower = |x: f32, y: f32| (400.0..416.0).contains(&x) && (-8.0..8.0).contains(&y);
        let (mut tops, mut asked) = (Squares::new(), 0);
        let mut meets = |from: [f32; 3], to: [f32; 3], loaded: bool| {
            let top = |x: f32, y: f32| {
                tops.at(x, y, || {
                    asked += 1;
                    Some(if tower(x, y) { 123.4 } else { 8.0 })
                })
            };
            first_over_line(from, to, top, |_| loaded)
        };
        let eye = [0.0, 0.0, 6.5];
        let hit = meets(eye, [900.0, 0.0, 200.0], false).unwrap();
        assert!((400.0..416.0).contains(&hit[0]));
        // Over it, past its side, in front of it, and where a ray would have met it
        assert_eq!(meets(eye, [900.0, 0.0, 330.0], false), None);
        assert_eq!(meets(eye, [900.0, 60.0, 200.0], false), None);
        assert_eq!(meets(eye, [398.0, 0.0, 60.0], false), None);
        assert_eq!(meets(eye, [900.0, 0.0, 200.0], true), None);
        // From a roof garden beside it, a line starting in its square is not cut off
        assert_eq!(meets([410.0, 0.0, 100.0], [900.0, 0.0, 300.0], false), None);
        // Wherever a wall stands in its square, it is found within 4 m or so of where it is
        for i in 0..32 {
            let wall = 403.0 + i as f32 * 0.25;
            let mut tops = |x: f32, _: f32| {
                let square = (x / HEIGHT_CELL_M).floor() * HEIGHT_CELL_M;
                Some(if square + HEIGHT_CELL_M > wall && square < wall + 60.0 { 123.4 } else { 8.0 })
            };
            assert!(!stands_at(wall - 4.5, 3.0, 50.0, &mut tops) && stands_at(wall + 4.5, 3.0, 50.0, &mut tops), "{wall}");
            assert!(!stands_at(wall + 64.5, 3.0, 50.0, &mut tops) && stands_at(wall + 55.5, 3.0, 50.0, &mut tops), "{wall}");
        }
        // The same line again asks the game nothing
        let before = asked;
        let mut again = |x: f32, y: f32| tops.at(x, y, || panic!("asked again"));
        assert!(before > 100 && again(404.0, 0.0) == Some(123.4));
        // A square 1024 further on shares its place, but not its height
        assert_eq!(tops.at(404.0 + 8192.0, 0.0, || Some(50.0)), Some(50.0));
        assert_eq!(tops.at(404.0, 0.0, || None), None);
    }

    /// Values read from the game at Bayfront, 2026-12-23 and 24.
    #[test]
    fn finds_the_street_and_what_stands_on_it() {
        let at = |high, low, hit, around: f32| {
            let s = settle(Some([high, low]), hit, 0.0, || around);
            [s.street, s.top].map(|z| (z * 10.0).round() / 10.0)
        };
        // Where no map is loaded: the bay (-8 with it loaded), deep water (deep enough to look right), the
        // quay, a hill
        assert_eq!(at(2.5, -8.5, None, 2.5), [-7.5, -7.5]);
        assert_eq!(at(2.5, -40.0, None, 2.5), [-15.0, -15.0]);
        assert_eq!(at(2.5, -0.2, None, 2.5), [1.9, 1.9]);
        assert_eq!(at(46.8, 44.1, None, 40.0), [46.2, 46.2]);
        // In the middle of a tower's roof, and at its edge, where the street begins
        assert_eq!(at(134.0, -0.2, None, 131.0), [1.9, 127.6]);
        assert_eq!(at(134.0, -0.2, None, 2.5), [1.9, 1.9]);
        // A building at the water's edge
        assert_eq!(at(21.9, -5.8, None, 2.5), [-4.8, -0.9]);
        // Where it is: beside a tower in the same square, on its roof, and in the bay
        assert_eq!(at(134.0, -0.2, Some(2.3), 134.0), [2.3, 2.3]);
        assert_eq!(at(134.0, -0.2, Some(133.1), 2.5), [1.9, 133.1]);
        assert_eq!(at(2.5, -8.5, Some(-8.0), 2.5), [-8.0, -8.0]);
        // Off the map
        assert_eq!(settle(None, None, 7.0, || 0.0), Surface { street: 7.0, top: 7.0 });
    }

    #[test]
    fn finds_bridges_under_a_foot() {
        // A bridge two squares wide over a bay running north, its deck about 17 m up, with a pylon; a town on
        // the shore from square 40 east; a buoy
        let mut map = |c: [i32; 2]| {
            Some(match c {
                [0..=1, 7] => [60.0, -9.0],
                [0..=1, _] => [20.0, -9.0],
                [-20, 3] => [6.0, -9.0],
                [40, _] => [50.0, -4.0],
                [x, _] if x > 40 => [50.0, 1.0],
                _ => [0.5, -9.0],
            })
        };
        let mut under = |x: f32, y: f32, r: f32| deck_within(x, y, r, &mut map);
        // On it, and with only an edge of the foot on it
        for (x, r) in [(8.0, 9.0), (8.0, 62.0), (-50.0, 62.0), (70.0, 62.0)] {
            assert!(under(x, 40.0, r).is_some_and(|z| (z - 18.8).abs() < 0.1), "{x} {r}: {:?}", under(x, 40.0, r));
        }
        assert_eq!(under(-80.0, 40.0, 62.0), None);
        assert_eq!(under(30.0, 40.0, 9.0), None);
        // Neither the buoy nor the houses at the water's edge
        assert_eq!(under(-156.0, 28.0, 40.0), None);
        assert_eq!(under(330.0, 40.0, 62.0), None);
    }
}
