//! CyberMenu v5.0 Phase 2：12 槽位持久化个人车库管理与 Phase 2 原生 C ABI 桥接层。
//!
//! 职责边界：
//! - 管理 `<data_dir>/cybermenu-garage.json`（调用方传入 `&Path`，绝不硬编码任何本机绝对路径）
//! - 原子写盘（同目录唯一临时文件 + 落盘刷新 + `fs::rename` 替换），断电或崩溃不损坏已有车库档案
//! - 维护 12 个个人车库槽位与安全屋车位（区分汽车 / 摩托），提供多车生成防重叠偏移解算
//! - 定义与 `v5_phase2_veh_weapons.hpp` 逐字节对齐的 `V5GarageVehicleRecord`（256B）与 `V5Phase2StatusOut`（32B）
//!
//! 第三方参考声明：持久化车库与安全屋车位逻辑参考 GPL-3.0 授权的 `affifuddin-hazam/persistent-cars`。
#![allow(dead_code)]

use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// 个人车库最大槽位数（0..11）。
pub const GARAGE_MAX_SLOTS: usize = 12;
/// 车库 JSON 持久化文件名。
pub const GARAGE_FILE_NAME: &str = "cybermenu-garage.json";
/// 当前 JSON 架构版本号。
pub const GARAGE_SCHEMA_VERSION: u32 = 1;
/// `reserved[76]` 内 GTA VI 扩展负载魔数（ASCII "V6G2"）。
pub const GARAGE_EXT_MAGIC: u32 = 0x5636_4732;
/// `reserved[76]` 内最多携带的 GTA VI 配件哈希数量。
pub const GARAGE_MAX_EXT_PARTS: usize = 16;

/// `mandy_v5_p2_tick` 控制标志位（与 C++ `v5_phase2` 严格一致）。
pub const FLAG_AUTO_STRIP_TRACKER: u32 = 1 << 0;
pub const FLAG_DUAL_WIELD: u32 = 1 << 1;
pub const FLAG_DRIVEBY_ANY: u32 = 1 << 2;
pub const FLAG_PERFECT_AIM: u32 = 1 << 3;

/// 与 C++ `v5_phase2::V5GarageVehicleRecord` 逐字节对齐的 256 字节冻结 ABI 结构。
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V5GarageVehicleRecord {
    pub model_hash: u32,
    pub primary_color: i32,
    pub secondary_color: i32,
    pub pearl_color: i32,
    pub wheel_color: i32,
    pub wheel_type: i32,
    pub window_tint: i32,
    pub livery: i32,
    pub plate_index: i32,
    pub custom_primary_rgb: [u8; 3],
    pub has_custom_primary: u8,
    pub custom_secondary_rgb: [u8; 3],
    pub has_custom_secondary: u8,
    pub neon_rgb: [u8; 3],
    pub neon_mask: u8,
    pub is_bike: u8,
    pub turbo: u8,
    pub xenon: u8,
    pub bulletproof_tires: u8,
    pub mods: [i8; 48],
    pub slot_x: f32,
    pub slot_y: f32,
    pub slot_z: f32,
    pub slot_heading: f32,
    pub plate: [u8; 16],
    pub display_name: [u8; 48],
    pub reserved: [u8; 76],
}

impl Default for V5GarageVehicleRecord {
    fn default() -> Self {
        Self {
            model_hash: 0,
            primary_color: -1,
            secondary_color: -1,
            pearl_color: -1,
            wheel_color: -1,
            wheel_type: -1,
            window_tint: -1,
            livery: -1,
            plate_index: -1,
            custom_primary_rgb: [0; 3],
            has_custom_primary: 0,
            custom_secondary_rgb: [0; 3],
            has_custom_secondary: 0,
            neon_rgb: [0; 3],
            neon_mask: 0,
            is_bike: 0,
            turbo: 0,
            xenon: 0,
            bulletproof_tires: 0,
            mods: [-1; 48],
            slot_x: 0.0,
            slot_y: 0.0,
            slot_z: 0.0,
            slot_heading: 0.0,
            plate: [0; 16],
            display_name: [0; 48],
            reserved: [0; 76],
        }
    }
}

/// 与 C++ `v5_phase2::V5Phase2StatusOut` 逐字节对齐的 32 字节状态快照。
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct V5Phase2StatusOut {
    pub dual_wield_active: u32,
    pub dual_wield_shots: u32,
    pub driveby_hook_installed: u32,
    pub perfect_aim_hook_installed: u32,
    pub trackers_stripped: u32,
    pub last_cmd_seq: u32,
    pub last_cmd_status: i32,
    pub active_garage_spawned: u32,
}

const _: () = assert!(std::mem::size_of::<V5GarageVehicleRecord>() == 256);
const _: () = assert!(std::mem::offset_of!(V5GarageVehicleRecord, custom_primary_rgb) == 36);
const _: () = assert!(std::mem::offset_of!(V5GarageVehicleRecord, mods) == 52);
const _: () = assert!(std::mem::offset_of!(V5GarageVehicleRecord, slot_x) == 100);
const _: () = assert!(std::mem::offset_of!(V5GarageVehicleRecord, plate) == 116);
const _: () = assert!(std::mem::offset_of!(V5GarageVehicleRecord, display_name) == 132);
const _: () = assert!(std::mem::offset_of!(V5GarageVehicleRecord, reserved) == 180);
const _: () = assert!(std::mem::size_of::<V5Phase2StatusOut>() == 32);

#[cfg(mandy_v3)]
unsafe extern "C" {
    pub fn mandy_v5_p2_tick(base: usize, flags: u32, out: *mut V5Phase2StatusOut) -> i32;
    pub fn mandy_v5_p2_strip_tracker(base: usize) -> i32;
    pub fn mandy_v5_p2_capture_vehicle(base: usize, out: *mut V5GarageVehicleRecord) -> i32;
    pub fn mandy_v5_p2_spawn_garage_vehicle(
        base: usize,
        rec: *const V5GarageVehicleRecord,
        summon_near_player: u32,
        out_handle: *mut u32,
    ) -> i32;
    pub fn mandy_v5_p2_read_current_slot(
        base: usize,
        out_x: *mut f32,
        out_y: *mut f32,
        out_z: *mut f32,
        out_heading: *mut f32,
        out_is_bike: *mut u8,
    ) -> i32;
    pub fn mandy_v5_p2_test() -> i32;
}

/// 安全屋停车位坐标与朝向（区分汽车车位与摩托/单车车位）。
#[derive(Clone, Debug, PartialEq)]
pub struct SafehouseSlot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub heading: f32,
    pub is_bike: bool,
    pub label: String,
}

impl Default for SafehouseSlot {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            heading: 0.0,
            is_bike: false,
            label: String::new(),
        }
    }
}

/// 个人车库单槽位载具记录（完整承载 C ABI 字段与 GTA VI 64 位模型哈希 / 配件列表）。
#[derive(Clone, Debug, PartialEq)]
pub struct GarageVehicle {
    pub model_hash: u32,
    pub model_hash_hi: u32,
    pub display_name: String,
    pub primary_color: i32,
    pub secondary_color: i32,
    pub pearl_color: i32,
    pub wheel_color: i32,
    pub wheel_type: i32,
    pub window_tint: i32,
    pub livery: i32,
    pub plate_index: i32,
    pub custom_primary_rgb: [u8; 3],
    pub has_custom_primary: bool,
    pub custom_secondary_rgb: [u8; 3],
    pub has_custom_secondary: bool,
    pub neon_rgb: [u8; 3],
    pub neon_mask: u8,
    pub is_bike: bool,
    pub turbo: bool,
    pub xenon: bool,
    pub bulletproof_tires: bool,
    pub mods: [i8; 48],
    pub part_hashes: Vec<u32>,
    pub slot_x: f32,
    pub slot_y: f32,
    pub slot_z: f32,
    pub slot_heading: f32,
    pub plate: String,
}

impl Default for GarageVehicle {
    fn default() -> Self {
        Self {
            model_hash: 0,
            model_hash_hi: 0,
            display_name: String::new(),
            primary_color: -1,
            secondary_color: -1,
            pearl_color: -1,
            wheel_color: -1,
            wheel_type: -1,
            window_tint: -1,
            livery: -1,
            plate_index: -1,
            custom_primary_rgb: [0; 3],
            has_custom_primary: false,
            custom_secondary_rgb: [0; 3],
            has_custom_secondary: false,
            neon_rgb: [0; 3],
            neon_mask: 0,
            is_bike: false,
            turbo: false,
            xenon: false,
            bulletproof_tires: false,
            mods: [-1; 48],
            part_hashes: Vec::new(),
            slot_x: 0.0,
            slot_y: 0.0,
            slot_z: 0.0,
            slot_heading: 0.0,
            plate: String::from("VICE6"),
        }
    }
}

impl GarageVehicle {
    /// 组合完整 64 位 GTA VI 载具模型哈希。
    pub fn model_hash_u64(&self) -> u64 {
        ((self.model_hash_hi as u64) << 32) | (self.model_hash as u64)
    }

    /// 对所有可裁剪字段执行安全范围规整，防止脏 JSON 或外部输入越界。
    pub fn sanitized(mut self) -> Self {
        self.primary_color = self.primary_color.clamp(-1, 255);
        self.secondary_color = self.secondary_color.clamp(-1, 255);
        self.pearl_color = self.pearl_color.clamp(-1, 255);
        self.wheel_color = self.wheel_color.clamp(-1, 255);
        self.wheel_type = self.wheel_type.clamp(-1, 31);
        self.window_tint = self.window_tint.clamp(-1, 15);
        self.livery = self.livery.clamp(-1, 127);
        self.plate_index = self.plate_index.clamp(-1, 15);
        self.neon_mask &= 0x0F;
        for m in &mut self.mods {
            *m = (*m).clamp(-1, 63);
        }
        self.part_hashes.retain(|&h| h != 0);
        if self.part_hashes.len() > GARAGE_MAX_EXT_PARTS {
            self.part_hashes.truncate(GARAGE_MAX_EXT_PARTS);
        }
        if !self.slot_x.is_finite() || self.slot_x.abs() > 32768.0 {
            self.slot_x = 0.0;
        }
        if !self.slot_y.is_finite() || self.slot_y.abs() > 32768.0 {
            self.slot_y = 0.0;
        }
        if !self.slot_z.is_finite() || self.slot_z.abs() > 4096.0 {
            self.slot_z = 0.0;
        }
        if !self.slot_heading.is_finite() {
            self.slot_heading = 0.0;
        }
        truncate_utf8_in_place(&mut self.plate, 15);
        truncate_utf8_in_place(&mut self.display_name, 47);
        self
    }

    /// 从 C ABI 结构体无损解包（自动识别 `reserved[76]` 内的 `V6G2` 扩展区）。
    pub fn from_record(rec: &V5GarageVehicleRecord) -> Self {
        let mut model_hash_hi = 0u32;
        let mut part_hashes = Vec::new();
        let magic = u32::from_le_bytes([
            rec.reserved[0],
            rec.reserved[1],
            rec.reserved[2],
            rec.reserved[3],
        ]);
        if magic == GARAGE_EXT_MAGIC {
            model_hash_hi = u32::from_le_bytes([
                rec.reserved[4],
                rec.reserved[5],
                rec.reserved[6],
                rec.reserved[7],
            ]);
            let count = (u32::from_le_bytes([
                rec.reserved[8],
                rec.reserved[9],
                rec.reserved[10],
                rec.reserved[11],
            ]) as usize)
                .min(GARAGE_MAX_EXT_PARTS);
            part_hashes.reserve(count);
            for i in 0..count {
                let off = 12 + i * 4;
                let h = u32::from_le_bytes([
                    rec.reserved[off],
                    rec.reserved[off + 1],
                    rec.reserved[off + 2],
                    rec.reserved[off + 3],
                ]);
                if h != 0 {
                    part_hashes.push(h);
                }
            }
        }
        Self {
            model_hash: rec.model_hash,
            model_hash_hi,
            display_name: cstr_bytes_to_string(&rec.display_name),
            primary_color: rec.primary_color,
            secondary_color: rec.secondary_color,
            pearl_color: rec.pearl_color,
            wheel_color: rec.wheel_color,
            wheel_type: rec.wheel_type,
            window_tint: rec.window_tint,
            livery: rec.livery,
            plate_index: rec.plate_index,
            custom_primary_rgb: rec.custom_primary_rgb,
            has_custom_primary: rec.has_custom_primary != 0,
            custom_secondary_rgb: rec.custom_secondary_rgb,
            has_custom_secondary: rec.has_custom_secondary != 0,
            neon_rgb: rec.neon_rgb,
            neon_mask: rec.neon_mask & 0x0F,
            is_bike: rec.is_bike != 0,
            turbo: rec.turbo != 0,
            xenon: rec.xenon != 0,
            bulletproof_tires: rec.bulletproof_tires != 0,
            mods: rec.mods,
            part_hashes,
            slot_x: rec.slot_x,
            slot_y: rec.slot_y,
            slot_z: rec.slot_z,
            slot_heading: rec.slot_heading,
            plate: cstr_bytes_to_string(&rec.plate),
        }
        .sanitized()
    }

    /// 打包为 256 字节 C ABI 结构体（含 `V6G2` 扩展区）。
    pub fn to_record(&self) -> V5GarageVehicleRecord {
        let clean = self.clone().sanitized();
        let mut rec = V5GarageVehicleRecord {
            model_hash: clean.model_hash,
            primary_color: clean.primary_color,
            secondary_color: clean.secondary_color,
            pearl_color: clean.pearl_color,
            wheel_color: clean.wheel_color,
            wheel_type: clean.wheel_type,
            window_tint: clean.window_tint,
            livery: clean.livery,
            plate_index: clean.plate_index,
            custom_primary_rgb: clean.custom_primary_rgb,
            has_custom_primary: u8::from(clean.has_custom_primary),
            custom_secondary_rgb: clean.custom_secondary_rgb,
            has_custom_secondary: u8::from(clean.has_custom_secondary),
            neon_rgb: clean.neon_rgb,
            neon_mask: clean.neon_mask,
            is_bike: u8::from(clean.is_bike),
            turbo: u8::from(clean.turbo),
            xenon: u8::from(clean.xenon),
            bulletproof_tires: u8::from(clean.bulletproof_tires),
            mods: clean.mods,
            slot_x: clean.slot_x,
            slot_y: clean.slot_y,
            slot_z: clean.slot_z,
            slot_heading: clean.slot_heading,
            plate: [0; 16],
            display_name: [0; 48],
            reserved: [0; 76],
        };
        write_cstr_bytes(&mut rec.plate, &clean.plate);
        write_cstr_bytes(&mut rec.display_name, &clean.display_name);

        if clean.model_hash_hi != 0 || !clean.part_hashes.is_empty() {
            rec.reserved[0..4].copy_from_slice(&GARAGE_EXT_MAGIC.to_le_bytes());
            rec.reserved[4..8].copy_from_slice(&clean.model_hash_hi.to_le_bytes());
            let cnt = clean.part_hashes.len().min(GARAGE_MAX_EXT_PARTS) as u32;
            rec.reserved[8..12].copy_from_slice(&cnt.to_le_bytes());
            for (i, &h) in clean.part_hashes.iter().take(GARAGE_MAX_EXT_PARTS).enumerate() {
                let off = 12 + i * 4;
                rec.reserved[off..off + 4].copy_from_slice(&h.to_le_bytes());
            }
        }
        rec
    }
}

/// 12 槽位持久化个人车库与安全屋车位管理器。
#[derive(Clone, Debug, PartialEq)]
pub struct GarageStore {
    slots: [Option<GarageVehicle>; GARAGE_MAX_SLOTS],
    safehouse_slots: Vec<SafehouseSlot>,
}

impl Default for GarageStore {
    fn default() -> Self {
        Self::new()
    }
}

static TMP_SERIAL: AtomicU64 = AtomicU64::new(1);

impl GarageStore {
    /// 创建空的 12 槽位车库。
    pub fn new() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
            safehouse_slots: Vec::new(),
        }
    }

    /// 拼装 `<data_dir>/cybermenu-garage.json` 路径（不硬编码任何盘符或目录）。
    pub fn file_path(data_dir: &Path) -> PathBuf {
        data_dir.join(GARAGE_FILE_NAME)
    }

    /// 从 `<data_dir>/cybermenu-garage.json` 加载车库；若文件不存在则返回空车库。
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        let path = Self::file_path(data_dir);
        if !path.exists() {
            return Ok(Self::new());
        }
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("读取个人车库文件失败 ({}): {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// 原子保存至 `<data_dir>/cybermenu-garage.json`（先写同目录临时文件、落盘刷新，再 `rename` 覆盖）。
    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        fs::create_dir_all(data_dir)
            .map_err(|e| format!("创建车库数据目录失败 ({}): {e}", data_dir.display()))?;
        let dest = Self::file_path(data_dir);
        let pid = std::process::id();
        let seq = TMP_SERIAL.fetch_add(1, Ordering::Relaxed);
        let tmp = data_dir.join(format!("{GARAGE_FILE_NAME}.tmp.{pid}.{seq}"));
        let payload = self.to_json();

        let write_res = (|| -> std::io::Result<()> {
            let mut file = fs::File::create(&tmp)?;
            file.write_all(payload.as_bytes())?;
            file.sync_all()?;
            Ok(())
        })();
        if let Err(e) = write_res {
            let _ = fs::remove_file(&tmp);
            return Err(format!("写入临时车库文件失败 ({}): {e}", tmp.display()));
        }
        if let Err(e) = fs::rename(&tmp, &dest) {
            let _ = fs::remove_file(&tmp);
            return Err(format!("原子替换个人车库文件失败 ({}): {e}", dest.display()));
        }
        Ok(())
    }

    pub fn slots(&self) -> &[Option<GarageVehicle>; GARAGE_MAX_SLOTS] {
        &self.slots
    }

    pub fn get_slot(&self, slot: usize) -> Option<&GarageVehicle> {
        self.slots.get(slot).and_then(Option::as_ref)
    }

    pub fn occupied_count(&self) -> usize {
        self.slots.iter().filter(|s| s.is_some()).count()
    }

    pub fn set_slot(&mut self, slot: usize, vehicle: GarageVehicle) -> Result<(), String> {
        if slot >= GARAGE_MAX_SLOTS {
            return Err(format!("车库槽位越界：{slot}（允许 0..{}）", GARAGE_MAX_SLOTS - 1));
        }
        self.slots[slot] = Some(vehicle.sanitized());
        Ok(())
    }

    /// 存入首个空闲槽位，返回分配的槽位索引。
    pub fn save_into_first_free(&mut self, vehicle: GarageVehicle) -> Result<usize, String> {
        let idx = self
            .slots
            .iter()
            .position(Option::is_none)
            .ok_or_else(|| format!("个人车库已满（共 {GARAGE_MAX_SLOTS} 个槽位），请先清空一个槽位"))?;
        self.slots[idx] = Some(vehicle.sanitized());
        Ok(idx)
    }

    pub fn clear_slot(&mut self, slot: usize) -> Option<GarageVehicle> {
        self.slots.get_mut(slot).and_then(Option::take)
    }

    pub fn safehouse_slots(&self) -> &[SafehouseSlot] {
        &self.safehouse_slots
    }

    /// 新增或更新同位置（2m 内同类型）的安全屋停车位，上限 12 个。
    pub fn upsert_safehouse_slot(&mut self, mut slot: SafehouseSlot) -> usize {
        if !slot.x.is_finite() { slot.x = 0.0; }
        if !slot.y.is_finite() { slot.y = 0.0; }
        if !slot.z.is_finite() { slot.z = 0.0; }
        if !slot.heading.is_finite() { slot.heading = 0.0; }
        truncate_utf8_in_place(&mut slot.label, 47);

        if let Some(i) = self.safehouse_slots.iter().position(|s| {
            s.is_bike == slot.is_bike && dist_3d((s.x, s.y, s.z), (slot.x, slot.y, slot.z)) < 2.0
        }) {
            self.safehouse_slots[i] = slot;
            return i;
        }
        if self.safehouse_slots.len() >= GARAGE_MAX_SLOTS {
            let last = GARAGE_MAX_SLOTS - 1;
            self.safehouse_slots[last] = slot;
            return last;
        }
        self.safehouse_slots.push(slot);
        self.safehouse_slots.len() - 1
    }

    pub fn clear_safehouse_slots(&mut self) {
        self.safehouse_slots.clear();
    }

    /// 为指定槽位载具解析生成坐标与朝向：
    /// 1. 优先匹配同类型（汽车 vs 摩托）且未被占用的安全屋停车位；
    /// 2. 否则回退到载具自身保存的坐标；
    /// 3. 若目标点附近存在其它已占用载具，按垂直车头方向左右交替步进防重叠偏移。
    pub fn resolve_spawn_pose(
        &self,
        slot: usize,
        occupied_positions: &[(f32, f32, f32)],
    ) -> Option<(f32, f32, f32, f32)> {
        let veh = self.get_slot(slot)?;
        let clearance = if veh.is_bike { 1.85f32 } else { 3.0f32 };

        // 优先挑选与车型一致的空闲安全屋车位（优先匹配最接近载具原车位者，否则按序号分配）
        let matching: Vec<&SafehouseSlot> = self
            .safehouse_slots
            .iter()
            .filter(|s| s.is_bike == veh.is_bike)
            .collect();

        let (base_x, base_y, base_z, heading) = if !matching.is_empty() {
            let preferred = matching
                .iter()
                .copied()
                .find(|s| {
                    dist_3d((s.x, s.y, s.z), (veh.slot_x, veh.slot_y, veh.slot_z)) < 2.0
                        && is_spot_clear((s.x, s.y, s.z), occupied_positions, clearance)
                })
                .or_else(|| {
                    // 按同类型槽位序号循环选择首个未被占用的车位
                    let same_kind_rank = self.slots[..slot]
                        .iter()
                        .filter_map(Option::as_ref)
                        .filter(|v| v.is_bike == veh.is_bike)
                        .count();
                    let n = matching.len();
                    (0..n)
                        .map(|k| matching[(same_kind_rank + k) % n])
                        .find(|s| is_spot_clear((s.x, s.y, s.z), occupied_positions, clearance))
                })
                .unwrap_or(matching[0]);
            (preferred.x, preferred.y, preferred.z, preferred.heading)
        } else {
            (veh.slot_x, veh.slot_y, veh.slot_z, veh.slot_heading)
        };

        let (fx, fy, fz) =
            apply_anti_overlap_offset((base_x, base_y, base_z), heading, veh.is_bike, occupied_positions);
        Some((fx, fy, fz, heading))
    }

    /// 构造已套用安全屋车位与防重叠偏移的 256B C ABI 记录，可直接传给 `mandy_v5_p2_spawn_garage_vehicle`。
    pub fn record_for_spawn(
        &self,
        slot: usize,
        occupied_positions: &[(f32, f32, f32)],
    ) -> Option<V5GarageVehicleRecord> {
        let mut veh = self.get_slot(slot)?.clone();
        if let Some((x, y, z, h)) = self.resolve_spawn_pose(slot, occupied_positions) {
            veh.slot_x = x;
            veh.slot_y = y;
            veh.slot_z = z;
            veh.slot_heading = h;
        }
        Some(veh.to_record())
    }

    /// 序列化为确定性、易读的 JSON 文本（零外部依赖）。
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(4096);
        let _ = writeln!(out, "{{");
        let _ = writeln!(out, "  \"version\": {GARAGE_SCHEMA_VERSION},");
        let _ = writeln!(out, "  \"safehouse_slots\": [");
        for (i, s) in self.safehouse_slots.iter().enumerate() {
            let comma = if i + 1 < self.safehouse_slots.len() { "," } else { "" };
            let _ = write!(
                out,
                "    {{\"x\": {}, \"y\": {}, \"z\": {}, \"heading\": {}, \"is_bike\": {}, \"label\": ",
                fmt_f32(s.x),
                fmt_f32(s.y),
                fmt_f32(s.z),
                fmt_f32(s.heading),
                s.is_bike
            );
            push_json_string(&mut out, &s.label);
            let _ = writeln!(out, "}}{comma}");
        }
        let _ = writeln!(out, "  ],");
        let _ = writeln!(out, "  \"slots\": [");
        for i in 0..GARAGE_MAX_SLOTS {
            let comma = if i + 1 < GARAGE_MAX_SLOTS { "," } else { "" };
            match &self.slots[i] {
                None => {
                    let _ = writeln!(out, "    null{comma}");
                }
                Some(v) => {
                    let _ = writeln!(out, "    {{");
                    let _ = writeln!(out, "      \"model_hash\": {},", v.model_hash);
                    let _ = writeln!(out, "      \"model_hash_hi\": {},", v.model_hash_hi);
                    out.push_str("      \"display_name\": ");
                    push_json_string(&mut out, &v.display_name);
                    out.push_str(",\n");
                    let _ = writeln!(out, "      \"primary_color\": {},", v.primary_color);
                    let _ = writeln!(out, "      \"secondary_color\": {},", v.secondary_color);
                    let _ = writeln!(out, "      \"pearl_color\": {},", v.pearl_color);
                    let _ = writeln!(out, "      \"wheel_color\": {},", v.wheel_color);
                    let _ = writeln!(out, "      \"wheel_type\": {},", v.wheel_type);
                    let _ = writeln!(out, "      \"window_tint\": {},", v.window_tint);
                    let _ = writeln!(out, "      \"livery\": {},", v.livery);
                    let _ = writeln!(out, "      \"plate_index\": {},", v.plate_index);
                    let _ = writeln!(
                        out,
                        "      \"custom_primary_rgb\": [{}, {}, {}],",
                        v.custom_primary_rgb[0], v.custom_primary_rgb[1], v.custom_primary_rgb[2]
                    );
                    let _ = writeln!(out, "      \"has_custom_primary\": {},", v.has_custom_primary);
                    let _ = writeln!(
                        out,
                        "      \"custom_secondary_rgb\": [{}, {}, {}],",
                        v.custom_secondary_rgb[0],
                        v.custom_secondary_rgb[1],
                        v.custom_secondary_rgb[2]
                    );
                    let _ = writeln!(out, "      \"has_custom_secondary\": {},", v.has_custom_secondary);
                    let _ = writeln!(
                        out,
                        "      \"neon_rgb\": [{}, {}, {}],",
                        v.neon_rgb[0], v.neon_rgb[1], v.neon_rgb[2]
                    );
                    let _ = writeln!(out, "      \"neon_mask\": {},", v.neon_mask);
                    let _ = writeln!(out, "      \"is_bike\": {},", v.is_bike);
                    let _ = writeln!(out, "      \"turbo\": {},", v.turbo);
                    let _ = writeln!(out, "      \"xenon\": {},", v.xenon);
                    let _ = writeln!(out, "      \"bulletproof_tires\": {},", v.bulletproof_tires);
                    out.push_str("      \"mods\": [");
                    for (mi, &mv) in v.mods.iter().enumerate() {
                        if mi > 0 { out.push_str(", "); }
                        let _ = write!(out, "{mv}");
                    }
                    out.push_str("],\n");
                    out.push_str("      \"part_hashes\": [");
                    for (pi, &ph) in v.part_hashes.iter().take(GARAGE_MAX_EXT_PARTS).enumerate() {
                        if pi > 0 { out.push_str(", "); }
                        let _ = write!(out, "{ph}");
                    }
                    out.push_str("],\n");
                    let _ = writeln!(out, "      \"slot_x\": {},", fmt_f32(v.slot_x));
                    let _ = writeln!(out, "      \"slot_y\": {},", fmt_f32(v.slot_y));
                    let _ = writeln!(out, "      \"slot_z\": {},", fmt_f32(v.slot_z));
                    let _ = writeln!(out, "      \"slot_heading\": {},", fmt_f32(v.slot_heading));
                    out.push_str("      \"plate\": ");
                    push_json_string(&mut out, &v.plate);
                    out.push('\n');
                    let _ = writeln!(out, "    }}{comma}");
                }
            }
        }
        let _ = writeln!(out, "  ]");
        let _ = writeln!(out, "}}");
        out
    }

    /// 从 JSON 文本反序列化 12 槽位车库与安全屋车位（容忍未知扩展字段以保持前向兼容）。
    pub fn from_json(text: &str) -> Result<Self, String> {
        let mut p = JsonParser::new(text);
        let root = p.parse_value()?;
        p.skip_ws();
        if !p.is_eof() {
            return Err("JSON 尾部存在多余字符".to_string());
        }
        let JsonVal::Object(entries) = root else {
            return Err("车库 JSON 根节点必须是对象".to_string());
        };
        let mut store = Self::new();
        for (k, val) in entries {
            match k.as_str() {
                "version" => {
                    let ver = val.as_u32().ok_or("version 字段必须为非负整数")?;
                    if ver == 0 || ver > GARAGE_SCHEMA_VERSION {
                        return Err(format!("不支持的车库 JSON 版本：{ver}"));
                    }
                }
                "safehouse_slots" => {
                    let JsonVal::Array(items) = val else {
                        return Err("safehouse_slots 必须为数组".to_string());
                    };
                    for item in items.into_iter().take(GARAGE_MAX_SLOTS) {
                        store.safehouse_slots.push(parse_safehouse_slot(item)?);
                    }
                }
                "slots" => {
                    let JsonVal::Array(items) = val else {
                        return Err("slots 必须为数组".to_string());
                    };
                    for (idx, item) in items.into_iter().take(GARAGE_MAX_SLOTS).enumerate() {
                        match item {
                            JsonVal::Null => store.slots[idx] = None,
                            other => store.slots[idx] = Some(parse_garage_vehicle(other)?),
                        }
                    }
                }
                _ => {} // 忽略未知字段以保持版本演进兼容
            }
        }
        Ok(store)
    }
}

// ============================================================================
// Phase 2 安全 Rust FFI 便捷包装（由协调器在 `mandy_v3` 构建中直接调用）
// ============================================================================

#[cfg(mandy_v3)]
pub fn p2_tick(base: usize, flags: u32) -> (i32, V5Phase2StatusOut) {
    let mut out = V5Phase2StatusOut::default();
    let rc = unsafe { mandy_v5_p2_tick(base, flags, &mut out) };
    (rc, out)
}

#[cfg(mandy_v3)]
pub fn p2_strip_tracker(base: usize) -> i32 {
    unsafe { mandy_v5_p2_strip_tracker(base) }
}

#[cfg(mandy_v3)]
pub fn p2_capture_vehicle(base: usize) -> Option<GarageVehicle> {
    let mut rec = V5GarageVehicleRecord::default();
    let rc = unsafe { mandy_v5_p2_capture_vehicle(base, &mut rec) };
    if rc > 0 {
        Some(GarageVehicle::from_record(&rec))
    } else {
        None
    }
}

#[cfg(mandy_v3)]
pub fn p2_spawn_garage_vehicle(
    base: usize,
    rec: &V5GarageVehicleRecord,
    summon_near_player: bool,
) -> (i32, u32) {
    let mut handle = 0u32;
    let rc = unsafe {
        mandy_v5_p2_spawn_garage_vehicle(base, rec, u32::from(summon_near_player), &mut handle)
    };
    (rc, handle)
}

#[cfg(mandy_v3)]
pub fn p2_read_current_slot(base: usize) -> Option<SafehouseSlot> {
    let (mut x, mut y, mut z, mut h, mut bike) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0u8);
    let rc = unsafe { mandy_v5_p2_read_current_slot(base, &mut x, &mut y, &mut z, &mut h, &mut bike) };
    if rc > 0 {
        Some(SafehouseSlot {
            x,
            y,
            z,
            heading: h,
            is_bike: bike != 0,
            label: if bike != 0 {
                String::from("安全屋摩托位")
            } else {
                String::from("安全屋车位")
            },
        })
    } else {
        None
    }
}

// ============================================================================
// 几何防重叠与 C 字符串辅助
// ============================================================================

fn dist_3d(a: (f32, f32, f32), b: (f32, f32, f32)) -> f32 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    let dz = a.2 - b.2;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn is_spot_clear(spot: (f32, f32, f32), occupied: &[(f32, f32, f32)], min_clear: f32) -> bool {
    let c2 = min_clear * min_clear;
    occupied.iter().all(|&o| {
        let dx = spot.0 - o.0;
        let dy = spot.1 - o.1;
        let dz = spot.2 - o.2;
        dx * dx + dy * dy + dz * dz >= c2
    })
}

/// 垂直于车头方向左右交替步进防重叠算法（与 C++ `compute_anti_overlap_spot` 一致）。
pub fn apply_anti_overlap_offset(
    base: (f32, f32, f32),
    heading_rad: f32,
    is_bike: bool,
    occupied: &[(f32, f32, f32)],
) -> (f32, f32, f32) {
    let min_clear = if is_bike { 1.85f32 } else { 3.0f32 };
    let step = if is_bike { 2.2f32 } else { 3.8f32 };
    if occupied.is_empty() || is_spot_clear(base, occupied, min_clear) {
        return base;
    }
    let rx = heading_rad.cos();
    let ry = heading_rad.sin();
    for &k in &[1i32, -1, 2, -2, 3, -3] {
        let d = (k as f32) * step;
        let cand = (base.0 + rx * d, base.1 + ry * d, base.2);
        if is_spot_clear(cand, occupied, min_clear) {
            return cand;
        }
    }
    let fx = -heading_rad.sin();
    let fy = heading_rad.cos();
    (base.0 + fx * (step * 1.4), base.1 + fy * (step * 1.4), base.2)
}

fn cstr_bytes_to_string(buf: &[u8]) -> String {
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

fn write_cstr_bytes(dst: &mut [u8], src: &str) {
    dst.fill(0);
    if dst.len() <= 1 {
        return;
    }
    let max_len = dst.len() - 1;
    let mut cut = src.len().min(max_len);
    while cut > 0 && !src.is_char_boundary(cut) {
        cut -= 1;
    }
    dst[..cut].copy_from_slice(&src.as_bytes()[..cut]);
}

fn truncate_utf8_in_place(s: &mut String, max_bytes: usize) {
    if s.len() <= max_bytes {
        return;
    }
    let mut cut = max_bytes;
    while cut > 0 && !s.is_char_boundary(cut) {
        cut -= 1;
    }
    s.truncate(cut);
}

fn fmt_f32(v: f32) -> String {
    if !v.is_finite() {
        return String::from("0.0");
    }
    let s = format!("{v:.4}");
    let trimmed = s.trim_end_matches('0');
    if trimmed.ends_with('.') {
        format!("{trimmed}0")
    } else {
        trimmed.to_string()
    }
}

fn push_json_string(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

// ============================================================================
// 零依赖轻量 JSON 解析器
// ============================================================================

#[derive(Debug)]
enum JsonVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Array(Vec<JsonVal>),
    Object(Vec<(String, JsonVal)>),
}

impl JsonVal {
    fn as_bool(&self) -> Option<bool> {
        match self {
            JsonVal::Bool(b) => Some(*b),
            _ => None,
        }
    }
    fn as_f32(&self) -> Option<f32> {
        match self {
            JsonVal::Num(n) if n.is_finite() => Some(*n as f32),
            _ => None,
        }
    }
    fn as_i32(&self) -> Option<i32> {
        match self {
            JsonVal::Num(n) if n.is_finite() => Some(*n as i64 as i32),
            _ => None,
        }
    }
    fn as_u32(&self) -> Option<u32> {
        match self {
            JsonVal::Num(n) if n.is_finite() && *n >= 0.0 => Some(*n as u64 as u32),
            _ => None,
        }
    }
    fn as_u8(&self) -> Option<u8> {
        self.as_u32().map(|v| v.min(255) as u8)
    }
    fn as_i8(&self) -> Option<i8> {
        self.as_i32().map(|v| v.clamp(i8::MIN as i32, i8::MAX as i32) as i8)
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            JsonVal::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> JsonParser<'a> {
    fn new(s: &'a str) -> Self {
        Self { bytes: s.as_bytes(), pos: 0, depth: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Result<JsonVal, String> {
        self.skip_ws();
        if self.depth > 32 {
            return Err("JSON 嵌套层数超限".to_string());
        }
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(JsonVal::Str),
            Some(b't') => self.expect_lit(b"true", JsonVal::Bool(true)),
            Some(b'f') => self.expect_lit(b"false", JsonVal::Bool(false)),
            Some(b'n') => self.expect_lit(b"null", JsonVal::Null),
            Some(b'-') | Some(b'0'..=b'9') => self.parse_number(),
            _ => Err(format!("偏移 {} 处存在非法 JSON 标记", self.pos)),
        }
    }

    fn expect_lit(&mut self, lit: &[u8], val: JsonVal) -> Result<JsonVal, String> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err(format!("偏移 {} 处字面量格式错误", self.pos))
        }
    }

    fn parse_object(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '{'
        self.depth += 1;
        let mut out = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonVal::Object(out));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(format!("偏移 {} 处缺少对象键名字符串", self.pos));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("偏移 {} 处缺少冒号", self.pos));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            out.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(JsonVal::Object(out));
                }
                _ => return Err(format!("偏移 {} 处对象缺少逗号或右花括号", self.pos)),
            }
        }
    }

    fn parse_array(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '['
        self.depth += 1;
        let mut out = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonVal::Array(out));
        }
        loop {
            let val = self.parse_value()?;
            out.push(val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(JsonVal::Array(out));
                }
                _ => return Err(format!("偏移 {} 处数组缺少逗号或右方括号", self.pos)),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.pos += 1; // '"'
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = self.peek().ok_or("字符串转义未结束")?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let hex = self
                            .bytes
                            .get(self.pos..self.pos + 4)
                            .ok_or("Unicode 转义不完整")?;
                        let hex_str = std::str::from_utf8(hex).map_err(|_| "Unicode 转义非法 UTF-8")?;
                        let cp = u32::from_str_radix(hex_str, 16).map_err(|_| "Unicode 转义十六进制错误")?;
                        self.pos += 4;
                        if let Some(c) = char::from_u32(cp) {
                            out.push(c);
                        }
                    }
                    _ => return Err(format!("未知转义字符 \\{}", esc as char)),
                }
            } else {
                let rest = std::str::from_utf8(&self.bytes[self.pos..])
                    .map_err(|_| "JSON 字符串包含非法 UTF-8 序列")?;
                let ch = rest.chars().next().ok_or("JSON 字符串提前结束")?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        Err("JSON 字符串缺少闭合引号".to_string())
    }

    fn parse_number(&mut self) -> Result<JsonVal, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b'0'..=b'9') = self.peek() {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while let Some(b'0'..=b'9') = self.peek() {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e') | Some(b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+') | Some(b'-')) {
                self.pos += 1;
            }
            while let Some(b'0'..=b'9') = self.peek() {
                self.pos += 1;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "数字编码无效")?;
        let n = s.parse::<f64>().map_err(|_| format!("非法数字：{s}"))?;
        if !n.is_finite() {
            return Err(format!("非有限浮点数：{s}"));
        }
        Ok(JsonVal::Num(n))
    }
}

fn parse_rgb3(val: &JsonVal) -> Result<[u8; 3], String> {
    let JsonVal::Array(arr) = val else {
        return Err("RGB 字段必须为 3 元数组".to_string());
    };
    if arr.len() < 3 {
        return Err("RGB 数组长度不足 3".to_string());
    }
    Ok([
        arr[0].as_u8().ok_or("RGB[0] 非法")?,
        arr[1].as_u8().ok_or("RGB[1] 非法")?,
        arr[2].as_u8().ok_or("RGB[2] 非法")?,
    ])
}

fn parse_safehouse_slot(val: JsonVal) -> Result<SafehouseSlot, String> {
    let JsonVal::Object(entries) = val else {
        return Err("safehouse_slots 元素必须为对象".to_string());
    };
    let mut s = SafehouseSlot::default();
    for (k, v) in entries {
        match k.as_str() {
            "x" => s.x = v.as_f32().ok_or("safehouse_slot.x 非法")?,
            "y" => s.y = v.as_f32().ok_or("safehouse_slot.y 非法")?,
            "z" => s.z = v.as_f32().ok_or("safehouse_slot.z 非法")?,
            "heading" => s.heading = v.as_f32().ok_or("safehouse_slot.heading 非法")?,
            "is_bike" => s.is_bike = v.as_bool().ok_or("safehouse_slot.is_bike 非法")?,
            "label" => s.label = v.as_str().ok_or("safehouse_slot.label 非法")?.to_string(),
            _ => {}
        }
    }
    truncate_utf8_in_place(&mut s.label, 47);
    Ok(s)
}

fn parse_garage_vehicle(val: JsonVal) -> Result<GarageVehicle, String> {
    let JsonVal::Object(entries) = val else {
        return Err("车库槽位元素必须为对象或 null".to_string());
    };
    let mut v = GarageVehicle::default();
    for (k, val) in entries {
        match k.as_str() {
            "model_hash" => v.model_hash = val.as_u32().ok_or("model_hash 非法")?,
            "model_hash_hi" => v.model_hash_hi = val.as_u32().ok_or("model_hash_hi 非法")?,
            "display_name" => v.display_name = val.as_str().ok_or("display_name 非法")?.to_string(),
            "primary_color" => v.primary_color = val.as_i32().ok_or("primary_color 非法")?,
            "secondary_color" => v.secondary_color = val.as_i32().ok_or("secondary_color 非法")?,
            "pearl_color" => v.pearl_color = val.as_i32().ok_or("pearl_color 非法")?,
            "wheel_color" => v.wheel_color = val.as_i32().ok_or("wheel_color 非法")?,
            "wheel_type" => v.wheel_type = val.as_i32().ok_or("wheel_type 非法")?,
            "window_tint" => v.window_tint = val.as_i32().ok_or("window_tint 非法")?,
            "livery" => v.livery = val.as_i32().ok_or("livery 非法")?,
            "plate_index" => v.plate_index = val.as_i32().ok_or("plate_index 非法")?,
            "custom_primary_rgb" => v.custom_primary_rgb = parse_rgb3(&val)?,
            "has_custom_primary" => v.has_custom_primary = val.as_bool().ok_or("has_custom_primary 非法")?,
            "custom_secondary_rgb" => v.custom_secondary_rgb = parse_rgb3(&val)?,
            "has_custom_secondary" => v.has_custom_secondary = val.as_bool().ok_or("has_custom_secondary 非法")?,
            "neon_rgb" => v.neon_rgb = parse_rgb3(&val)?,
            "neon_mask" => v.neon_mask = val.as_u8().ok_or("neon_mask 非法")?,
            "is_bike" => v.is_bike = val.as_bool().ok_or("is_bike 非法")?,
            "turbo" => v.turbo = val.as_bool().ok_or("turbo 非法")?,
            "xenon" => v.xenon = val.as_bool().ok_or("xenon 非法")?,
            "bulletproof_tires" => v.bulletproof_tires = val.as_bool().ok_or("bulletproof_tires 非法")?,
            "mods" => {
                let JsonVal::Array(arr) = val else {
                    return Err("mods 必须为数组".to_string());
                };
                for (i, item) in arr.iter().take(48).enumerate() {
                    v.mods[i] = item.as_i8().ok_or("mods 元素非法")?;
                }
            }
            "part_hashes" => {
                let JsonVal::Array(arr) = val else {
                    return Err("part_hashes 必须为数组".to_string());
                };
                v.part_hashes.clear();
                for item in arr.iter().take(GARAGE_MAX_EXT_PARTS) {
                    let h = item.as_u32().ok_or("part_hashes 元素非法")?;
                    if h != 0 {
                        v.part_hashes.push(h);
                    }
                }
            }
            "slot_x" => v.slot_x = val.as_f32().ok_or("slot_x 非法")?,
            "slot_y" => v.slot_y = val.as_f32().ok_or("slot_y 非法")?,
            "slot_z" => v.slot_z = val.as_f32().ok_or("slot_z 非法")?,
            "slot_heading" => v.slot_heading = val.as_f32().ok_or("slot_heading 非法")?,
            "plate" => v.plate = val.as_str().ok_or("plate 非法")?.to_string(),
            _ => {}
        }
    }
    Ok(v.sanitized())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_car() -> GarageVehicle {
        let mut mods = [-1i8; 48];
        mods[0] = 3;
        mods[11] = 4;
        mods[18] = 1;
        mods[47] = 7;
        GarageVehicle {
            model_hash: 0x3FEF_4C16,
            model_hash_hi: 0xE72C_8698,
            display_name: String::from("低趴警车 \"Lowline\" \\ 改"),
            primary_color: 12,
            secondary_color: 27,
            pearl_color: 70,
            wheel_color: 156,
            wheel_type: 7,
            window_tint: 2,
            livery: 4,
            plate_index: 1,
            custom_primary_rgb: [15, 220, 255],
            has_custom_primary: true,
            custom_secondary_rgb: [255, 40, 120],
            has_custom_secondary: true,
            neon_rgb: [0, 255, 200],
            neon_mask: 0x0F,
            is_bike: false,
            turbo: true,
            xenon: true,
            bulletproof_tires: true,
            mods,
            part_hashes: vec![0x964A_9DD9, 0x8B1E_A617, 0xDC4A_C3FF],
            slot_x: 1966.25,
            slot_y: 1587.5,
            slot_z: 4.54,
            slot_heading: 1.5708,
            plate: String::from("CYBER6"),
        }
    }

    fn temp_test_dir(tag: &str) -> PathBuf {
        let seq = TMP_SERIAL.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "cybermenu_v5_garage_test_{}_{}_{}",
            std::process::id(),
            tag,
            seq
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    #[test]
    fn abi_record_roundtrip_preserves_64bit_model_and_parts() {
        let orig = sample_car();
        assert_eq!(orig.model_hash_u64(), 0xE72C_8698_3FEF_4C16);

        let rec = orig.to_record();
        assert_eq!(std::mem::size_of_val(&rec), 256);
        let decoded = GarageVehicle::from_record(&rec);

        assert_eq!(decoded.model_hash_u64(), orig.model_hash_u64());
        assert_eq!(decoded.display_name, orig.display_name);
        assert_eq!(decoded.primary_color, orig.primary_color);
        assert_eq!(decoded.secondary_color, orig.secondary_color);
        assert_eq!(decoded.pearl_color, orig.pearl_color);
        assert_eq!(decoded.wheel_color, orig.wheel_color);
        assert_eq!(decoded.wheel_type, orig.wheel_type);
        assert_eq!(decoded.window_tint, orig.window_tint);
        assert_eq!(decoded.livery, orig.livery);
        assert_eq!(decoded.plate_index, orig.plate_index);
        assert_eq!(decoded.custom_primary_rgb, orig.custom_primary_rgb);
        assert_eq!(decoded.has_custom_primary, orig.has_custom_primary);
        assert_eq!(decoded.custom_secondary_rgb, orig.custom_secondary_rgb);
        assert_eq!(decoded.has_custom_secondary, orig.has_custom_secondary);
        assert_eq!(decoded.neon_rgb, orig.neon_rgb);
        assert_eq!(decoded.neon_mask, orig.neon_mask);
        assert_eq!(decoded.is_bike, orig.is_bike);
        assert_eq!(decoded.turbo, orig.turbo);
        assert_eq!(decoded.xenon, orig.xenon);
        assert_eq!(decoded.bulletproof_tires, orig.bulletproof_tires);
        assert_eq!(decoded.mods, orig.mods);
        assert_eq!(decoded.part_hashes, orig.part_hashes);
        assert!((decoded.slot_x - orig.slot_x).abs() < 1e-3);
        assert!((decoded.slot_y - orig.slot_y).abs() < 1e-3);
        assert!((decoded.slot_z - orig.slot_z).abs() < 1e-3);
        assert!((decoded.slot_heading - orig.slot_heading).abs() < 1e-4);
        assert_eq!(decoded.plate, orig.plate);
    }

    #[test]
    fn sanitization_clamps_out_of_range_values_and_utf8_boundaries() {
        let mut dirty = GarageVehicle::default();
        dirty.primary_color = 999;
        dirty.secondary_color = -100;
        dirty.neon_mask = 0xFF;
        dirty.mods[0] = 120;
        dirty.mods[1] = -50;
        dirty.slot_x = f32::NAN;
        dirty.slot_y = f32::INFINITY;
        dirty.slot_z = 99999.0;
        dirty.part_hashes = (1..=32).collect();
        dirty.display_name = "赛博超跑测试名称超长字符截断验证一二三四五六七八九十".to_string();
        dirty.plate = "12345678901234567890".to_string();

        let clean = dirty.sanitized();
        assert_eq!(clean.primary_color, 255);
        assert_eq!(clean.secondary_color, -1);
        assert_eq!(clean.neon_mask, 0x0F);
        assert_eq!(clean.mods[0], 63);
        assert_eq!(clean.mods[1], -1);
        assert_eq!((clean.slot_x, clean.slot_y, clean.slot_z), (0.0, 0.0, 0.0));
        assert_eq!(clean.part_hashes.len(), GARAGE_MAX_EXT_PARTS);
        assert!(clean.display_name.len() <= 47);
        assert!(clean.plate.len() <= 15);
    }

    #[test]
    fn json_roundtrip_and_atomic_disk_persistence_work() {
        let dir = temp_test_dir("atomic");
        // 文件不存在时返回空车库
        let empty = GarageStore::load(&dir).expect("load missing returns empty");
        assert_eq!(empty.occupied_count(), 0);

        let mut store = GarageStore::new();
        let idx0 = store.save_into_first_free(sample_car()).expect("slot 0");
        assert_eq!(idx0, 0);

        let mut bike = GarageVehicle::default();
        bike.model_hash = 0x1122_3344;
        bike.display_name = String::from("霓虹机车");
        bike.is_bike = true;
        bike.slot_x = 100.0;
        bike.slot_y = 200.0;
        bike.slot_z = 12.0;
        store.set_slot(11, bike.clone()).expect("slot 11");

        store.upsert_safehouse_slot(SafehouseSlot {
            x: 1960.0,
            y: 1580.0,
            z: 4.5,
            heading: 0.0,
            is_bike: false,
            label: String::from("酒店汽车位 A"),
        });
        store.upsert_safehouse_slot(SafehouseSlot {
            x: 1968.0,
            y: 1582.0,
            z: 4.5,
            heading: 0.5,
            is_bike: true,
            label: String::from("酒店摩托位 B"),
        });

        store.save(&dir).expect("initial atomic save");
        // 二次覆盖写盘验证原子替换且不残留 .tmp 文件
        store.save(&dir).expect("overwrite atomic save");

        let leftovers: Vec<_> = fs::read_dir(&dir)
            .expect("read_dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".tmp."))
            .collect();
        assert!(leftovers.is_empty(), "leftover temp files: {leftovers:?}");

        let loaded = GarageStore::load(&dir).expect("reload saved json");
        assert_eq!(loaded.occupied_count(), 2);
        assert_eq!(loaded.get_slot(0).unwrap().display_name, sample_car().display_name);
        assert_eq!(loaded.get_slot(0).unwrap().part_hashes, sample_car().part_hashes);
        assert_eq!(loaded.get_slot(11).unwrap().is_bike, true);
        assert_eq!(loaded.safehouse_slots().len(), 2);
        assert_eq!(loaded.safehouse_slots()[1].label, "酒店摩托位 B");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn json_parser_tolerates_unknown_fields_and_rejects_malformed_input() {
        let with_extra = r#"{
            "version": 1,
            "future_flag": true,
            "safehouse_slots": [],
            "slots": [
                {"model_hash": 42, "display_name": "Test\u0020Car", "unknown_nested": [1, 2, {"a": "b"}]}
            ]
        }"#;
        let parsed = GarageStore::from_json(with_extra).expect("tolerate unknown fields");
        assert_eq!(parsed.get_slot(0).unwrap().model_hash, 42);
        assert_eq!(parsed.get_slot(0).unwrap().display_name, "Test Car");

        assert!(GarageStore::from_json("{invalid").is_err());
        assert!(GarageStore::from_json(r#"{"version": 99}"#).is_err());
        assert!(GarageStore::from_json("[]").is_err());
    }

    #[test]
    fn car_vs_bike_safehouse_slots_and_anti_overlap_spacing_work() {
        let mut store = GarageStore::new();
        store.upsert_safehouse_slot(SafehouseSlot {
            x: 100.0,
            y: 200.0,
            z: 10.0,
            heading: 0.0,
            is_bike: false,
            label: String::from("Car 1"),
        });
        store.upsert_safehouse_slot(SafehouseSlot {
            x: 110.0,
            y: 200.0,
            z: 10.0,
            heading: 0.0,
            is_bike: false,
            label: String::from("Car 2"),
        });
        store.upsert_safehouse_slot(SafehouseSlot {
            x: 120.0,
            y: 200.0,
            z: 10.0,
            heading: 0.0,
            is_bike: true,
            label: String::from("Bike 1"),
        });

        let mut car0 = GarageVehicle::default();
        car0.model_hash = 1;
        car0.is_bike = false;
        let mut car1 = GarageVehicle::default();
        car1.model_hash = 2;
        car1.is_bike = false;
        let mut bike0 = GarageVehicle::default();
        bike0.model_hash = 3;
        bike0.is_bike = true;

        store.set_slot(0, car0).unwrap();
        store.set_slot(1, car1).unwrap();
        store.set_slot(2, bike0).unwrap();

        // 槽位 0 与槽位 1 分配不同汽车安全屋位，槽位 2 精确匹配摩托安全屋位
        let p0 = store.resolve_spawn_pose(0, &[]).unwrap();
        assert!((p0.0 - 100.0).abs() < 0.01);
        let p1 = store.resolve_spawn_pose(1, &[(p0.0, p0.1, p0.2)]).unwrap();
        assert!((p1.0 - 110.0).abs() < 0.01);
        let pb = store.resolve_spawn_pose(2, &[(p0.0, p0.1, p0.2), (p1.0, p1.1, p1.2)]).unwrap();
        assert!((pb.0 - 120.0).abs() < 0.01);

        // 当两个汽车位均已被占用时，启用防重叠偏移（垂直车头方向 +3.8m）
        let p_overlap = store
            .resolve_spawn_pose(0, &[(100.0, 200.0, 10.0), (110.0, 200.0, 10.0)])
            .unwrap();
        assert!((p_overlap.0 - 103.8).abs() < 0.05);

        // 摩托位被占用时采用更紧凑的 2.2m 偏移
        let pb_overlap = store.resolve_spawn_pose(2, &[(120.0, 200.0, 10.0)]).unwrap();
        assert!((pb_overlap.0 - 122.2).abs() < 0.05);
    }

    #[test]
    fn twelve_slot_capacity_and_clear_work() {
        let mut store = GarageStore::new();
        for i in 0..GARAGE_MAX_SLOTS {
            let mut v = GarageVehicle::default();
            v.model_hash = (i as u32) + 1;
            assert_eq!(store.save_into_first_free(v).unwrap(), i);
        }
        assert_eq!(store.occupied_count(), GARAGE_MAX_SLOTS);
        assert!(store.save_into_first_free(GarageVehicle::default()).is_err());

        let removed = store.clear_slot(5).expect("clear slot 5");
        assert_eq!(removed.model_hash, 6);
        assert_eq!(store.occupied_count(), GARAGE_MAX_SLOTS - 1);
        let mut v = GarageVehicle::default();
        v.model_hash = 999;
        assert_eq!(store.save_into_first_free(v).unwrap(), 5);
    }

    #[cfg(mandy_v3)]
    #[test]
    fn native_v5_phase2_invariants_pass() {
        assert_eq!(unsafe { mandy_v5_p2_test() }, 0);
    }
}
