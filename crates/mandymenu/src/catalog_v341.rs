//! 同构建本地化名称，只读查询。菜单线程发起请求，游戏脚本线程分批推进。
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

const MAX_ROWS: usize = 192;
const MAX_JOB_AGE: Duration = Duration::from_secs(45);

#[repr(C)]
#[derive(Clone, Copy)]
struct CatalogRow {
    loadout_id: u32,
    item_type: u32,
    name: [u8; 128],
}

impl CatalogRow {
    const EMPTY: Self = Self { loadout_id: 0, item_type: 0, name: [0; 128] };
}

#[repr(C)]
#[derive(Default)]
struct CatalogReport {
    definitions: u32,
    weapon_types: u32,
    preset_count: u32,
    give_count: u32,
    single_weapon_loadouts: u32,
    localized: u32,
    missing_label: u32,
    ambiguous: u32,
}

const _: () = assert!(size_of::<CatalogRow>() == 136 && size_of::<CatalogReport>() == 32);
const _: () = assert!(MAX_ROWS <= u32::MAX as usize);

unsafe extern "C" {
    fn mandy_v23_vehicle_seats(base: usize, model: u64) -> i32;
    fn mandy_v341_catalog_probe(
        base: usize,
        generation: u32,
        rows: *mut CatalogRow,
        capacity: u32,
        report: *mut CatalogReport,
    ) -> i32;
}

struct Request {
    base: usize,
    generation: u32,
    started: Instant,
    rows: Vec<CatalogRow>,
    status: Option<i32>,
}

#[derive(Default)]
struct Queue {
    generation: u32,
    request: Option<Request>,
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue { generation: 0, request: None });
pub(in super::super) static PENDING: AtomicBool = AtomicBool::new(false);

pub(super) fn start(base: usize) -> u32 {
    let mut queue = QUEUE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    queue.generation = queue.generation.wrapping_add(1).max(1);
    let generation = queue.generation;
    queue.request = Some(Request {
        base, generation, started: Instant::now(),
        rows: vec![CatalogRow::EMPTY; MAX_ROWS], status: None,
    });
    PENDING.store(true, Ordering::Relaxed);
    generation
}

pub(super) fn cancel(generation: u32) {
    let mut queue = QUEUE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if queue.request.as_ref().is_some_and(|request| request.generation == generation) {
        queue.request = None;
        PENDING.store(false, Ordering::Relaxed);
    }
}

pub(super) fn take(generation: u32) -> Option<Vec<(u32, u32, String)>> {
    let mut queue = QUEUE.try_lock().ok()?;
    let request = queue.request.as_ref().filter(|request| request.generation == generation)?;
    let status = request.status.or_else(|| (request.started.elapsed() > MAX_JOB_AGE).then_some(1))?;
    let request = queue.request.take()?;
    PENDING.store(false, Ordering::Relaxed);
    drop(queue);
    Some(if status == 0 { decoded_rows(&request.rows) } else { Vec::new() })
}

fn decoded_rows(rows: &[CatalogRow]) -> Vec<(u32, u32, String)> {
    rows.iter().filter_map(|row| {
        let end = row.name.iter().position(|&byte| byte == 0)?;
        let name = std::str::from_utf8(&row.name[..end]).ok()?.trim();
        (row.loadout_id != 0 && row.item_type != 0 && !name.is_empty() && !name.chars().any(char::is_control))
            .then(|| (row.loadout_id, row.item_type, name.to_owned()))
    }).collect()
}

struct SeatRequest {
    base: usize,
    model: u64,
    started: Instant,
    result: Option<i32>,
}

static SEATS: Mutex<Option<SeatRequest>> = Mutex::new(None);
static SEATS_PENDING: AtomicBool = AtomicBool::new(false);
const SEAT_AGE: Duration = Duration::from_secs(2);

pub(in super::super) fn pending() -> bool {
    PENDING.load(Ordering::Relaxed) || SEATS_PENDING.load(Ordering::Relaxed)
}

pub(super) fn request_seats(base: usize, model: u64) -> bool {
    let Ok(mut slot) = SEATS.try_lock() else { return false; };
    if slot.is_some() || base == 0 || model == 0 {
        return false;
    }
    *slot = Some(SeatRequest { base, model, started: Instant::now(), result: None });
    SEATS_PENDING.store(true, Ordering::Relaxed);
    true
}

pub(super) fn cancel_seats() {
    if SEATS_PENDING.load(Ordering::Relaxed) && let Ok(mut slot) = SEATS.try_lock() {
        *slot = None;
        SEATS_PENDING.store(false, Ordering::Relaxed);
    }
}

pub(super) fn take_seats(base: usize) -> Option<(u64, Option<u8>)> {
    let mut slot = SEATS.try_lock().ok()?;
    let job = slot.as_ref()?;
    let current = job.base == base && job.started.elapsed() < SEAT_AGE;
    if current && job.result.is_none() {
        return None;
    }
    let job = slot.take()?;
    SEATS_PENDING.store(false, Ordering::Relaxed);
    let value = job.result?;
    let seats = u8::try_from(value).ok().filter(|n| (1..=64).contains(n));
    current.then_some((job.model, seats))
}

fn seat_tick(base: usize) {
    if !SEATS_PENDING.load(Ordering::Relaxed) { return; }
    let Ok(mut slot) = SEATS.try_lock() else { return; };
    let Some(job) = slot.as_mut() else { return; };
    if job.base != base || job.started.elapsed() > SEAT_AGE {
        *slot = None;
        SEATS_PENDING.store(false, Ordering::Relaxed);
        return;
    }
    if job.result.is_some() || !crate::overlay::capture_active() { return; }
    // SAFETY: 同一个受检脚本调度入口，原生函数再次核验场景、线程与构建标识。
    let value = unsafe { mandy_v23_vehicle_seats(base, job.model) };
    if value != 0 {
        job.result = Some(value);
        SEATS_PENDING.store(false, Ordering::Relaxed);
    }
}

/// 只从已验证的脚本调度桥调用。C++ 对单次遍历量和一帧调用次数设限。
#[inline(never)]
pub(in super::super) fn script_tick(base: usize) {
    seat_tick(base);
    if !PENDING.load(Ordering::Relaxed) { return; }
    let (generation, mut rows) = {
        let Ok(mut queue) = QUEUE.try_lock() else { return };
        let Some(request) = &mut queue.request else { return };
        if request.base != base || request.status.is_some() || request.rows.is_empty() { return }
        if request.started.elapsed() > MAX_JOB_AGE || !crate::overlay::capture_active() {
            request.status = Some(1);
            PENDING.store(false, Ordering::Relaxed);
            return;
        }
        (request.generation, std::mem::take(&mut request.rows))
    };
    let mut report = CatalogReport::default();
    // SAFETY: 当前线程持有输出缓冲区。引擎读调用期间不持有菜单队列锁。
    let status = unsafe {
        mandy_v341_catalog_probe(base, generation, rows.as_mut_ptr(), MAX_ROWS as u32, &mut report)
    };
    let mut queue = QUEUE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(request) = queue.request.as_mut().filter(|request| request.generation == generation) else { return };
    if !crate::overlay::capture_active() {
        request.status = Some(1);
        PENDING.store(false, Ordering::Relaxed);
        return;
    }
    request.rows = rows;
    if !matches!(status, 1 | 5) {
        request.status = Some(status);
        PENDING.store(false, Ordering::Relaxed);
        tracing::info!(
            status,
            definitions = report.definitions,
            weapon_types = report.weapon_types,
            single_weapon_loadouts = report.single_weapon_loadouts,
            localized = report.localized,
            missing_label = report.missing_label,
            ambiguous = report.ambiguous,
            "mandymenu: in-game weapon catalog probe"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_only_terminated_nonempty_utf8_game_names() {
        let mut valid = CatalogRow { loadout_id: 7, item_type: 4, name: [0; 128] };
        valid.name[..6].copy_from_slice("手枪".as_bytes());
        let mut invalid = valid;
        invalid.name[0] = 0xff;
        let mut unterminated = valid;
        unterminated.name[6..].fill(b'x');
        assert_eq!(decoded_rows(&[CatalogRow::EMPTY, valid, invalid, unterminated]), [(7, 4, "手枪".to_string())]);
    }
}
