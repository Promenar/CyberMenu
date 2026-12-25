//! 当前角色衣柜与 NPC 外观，跨帧操作按完整句柄和模型复核。
use super::*;
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::Path,
    sync::OnceLock,
};

const LIMIT: usize = 160;
const WAIT: Duration = Duration::from_secs(9);
const POLL: Duration = Duration::from_millis(200);
const FILE: &str = "npc-appearances-v1.txt";
const HEADER: &str = "# MandyMenu npc-appearances-v1";
const STOCK_FILE: &str = "npc-stock-looks-v1.txt";
const STOCK_HEADER: &str = "# MandyMenu npc-stock-looks-v1";
const HATS: u32 = 0x9925_C067;

#[derive(Clone, Copy, Eq, PartialEq)]
#[repr(C)]
struct Actor {
    handle: u32,
    pad: u32,
    model: u64,
}
impl Actor {
    fn new(handle: u32, model: u64) -> Self {
        Self { handle, pad: 0, model }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
#[repr(C)]
struct Piece {
    lo: u64,
    hi: u32,
    category: u32,
    item: u32,
    pad: u32,
}
impl Piece {
    fn keyed(self) -> bool {
        self.item != 0 && self.lo as u32 == self.item && self.hi >> 24 == 0xFF && self.hi & 0xF == 1
    }
    fn matches(self, observed: Self) -> bool {
        self.item == observed.item
            && (self.category == 0 || self.category == observed.category)
            && (!self.keyed() || (self.lo == observed.lo && self.hi & 0xFF00_FFFF == observed.hi & 0xFF00_FFFF))
    }
    fn worn(self, pieces: &[Self]) -> bool {
        pieces.iter().any(|&p| self.matches(p))
    }
}

const _: () = assert!(size_of::<Actor>() == 16 && size_of::<Piece>() == 24);
unsafe extern "C" {
    fn mandy_v22_wardrobe_ready(base: usize) -> i32;
    fn mandy_v22_worn(base: usize, actor: &Actor, out: *mut Piece, capacity: u32) -> i32;
    fn mandy_v22_gender(base: usize, actor: &Actor) -> i32;
    fn mandy_v22_build_piece(base: usize, actor: &Actor, item: u32, pack: u32, out: &mut Piece) -> i32;
    fn mandy_v22_put_piece(base: usize, actor: &Actor, piece: &Piece, current_only: i32) -> i32;
    fn mandy_v22_take_piece(base: usize, actor: &Actor, piece: &Piece) -> i32;
    fn mandy_v22_look_key(base: usize, actor: &Actor, index: u32, out: &mut u64) -> i32;
    fn mandy_v22_put_look(base: usize, actor: &Actor, index: u32, expected: u64) -> i32;
    fn mandy_v22_stock_bank(base: usize, model: u64, index: u32, look_lo: u64, look_hi: u32) -> i32;
    fn mandy_v22_stock_probe(
        base: usize,
        actor: &Actor,
        look_lo: u64,
        look_hi: u32,
        hat_lo: u64,
        hat_hi: u32,
    ) -> i32;
}

fn current(base: usize) -> Option<Actor> {
    if base == 0 || !SCRIPT.hooked.load(Ordering::Relaxed) {
        return None;
    }
    // SAFETY: 当前实体只在已验证的脚本锁中读取。
    unsafe {
        with_script_lock(base, || {
            let handle = npc::player_id(base)?;
            let ped = by_handle(base, handle)?;
            let info = *((ped + ENTITY_MODEL) as *const usize);
            if info == 0 {
                return None;
            }
            let model = *((info + MODEL_HASH) as *const u64);
            (model != 0).then(|| Actor::new(handle, model))
        })
    }
}
fn ready(base: usize) -> bool {
    // SAFETY: 仅检查当前会话已验证的桥接和线程状态。
    base != 0 && unsafe { mandy_v22_wardrobe_ready(base) } == 1
}
fn worn(base: usize, actor: Actor) -> Option<Vec<Piece>> {
    worn_with_count(base, actor).map(|(parts, _)| parts)
}
fn worn_with_count(base: usize, actor: Actor) -> Option<(Vec<Piece>, usize)> {
    let mut parts = vec![Piece::default(); LIMIT];
    // SAFETY: 桥接复核目标身份，容量与缓冲区大小一致。
    let n = unsafe { mandy_v22_worn(base, &actor, parts.as_mut_ptr(), LIMIT as u32) };
    if !(1..=LIMIT as i32).contains(&n) {
        return None;
    }
    parts.truncate(n as usize);
    for p in &mut parts {
        if p.keyed() {
            p.hi = (p.hi & 0xFF00_FFFF) | 0x000F_0000;
        } else {
            p.lo = 0;
            p.hi = 0;
        }
    }
    parts.sort_unstable();
    parts.dedup();
    Some((parts, n as usize))
}

const GROUPS: [(&str, &str); 5] =
    [("上装", "Tops"), ("下装", "Bottoms"), ("帽子", "Hats"), ("眼镜", "Glasses"), ("发型", "Hairstyles")];
struct Item {
    key: (u32, u32),
    gender: u8,
    group: u8,
}
#[derive(Default)]
struct Catalog {
    items: Vec<Item>,
    groups: [[Vec<usize>; GROUPS.len()]; 2],
    parts: BTreeMap<u32, bool>,
}

fn hex32(s: &str) -> Option<u32> {
    (s.len() == 8 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(s, 16).ok())
        .flatten()
}
fn hex64(s: &str) -> Option<u64> {
    (s.len() == 16 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .then(|| u64::from_str_radix(s, 16).ok())
        .flatten()
}
fn catalog() -> &'static Catalog {
    static DATA: OnceLock<Catalog> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut d = Catalog::default();
        for line in include_str!("../data/wardrobe-items-v22.tsv").lines() {
            let mut f = line.split_whitespace();
            let Some(first) = f.next() else { continue };
            if first == "part" {
                if let (Some(category), Some(remove)) = (f.next().and_then(hex32), f.next()) {
                    d.parts.insert(category, remove == "1");
                }
                continue;
            }
            if let (Some(item), Some(pack), Some(gender), Some(group)) = (
                hex32(first),
                f.next().and_then(hex32),
                f.next().and_then(|v| v.parse::<u8>().ok()),
                f.next().and_then(|v| v.parse::<u8>().ok()),
            ) && gender <= 2
                && usize::from(group) < GROUPS.len()
            {
                for (sex, groups) in d.groups.iter_mut().enumerate() {
                    if gender == 0 || usize::from(gender) == sex + 1 {
                        groups[usize::from(group)].push(d.items.len());
                    }
                }
                d.items.push(Item { key: (item, pack), gender, group });
            }
        }
        d
    })
}
pub(super) fn category_title(group: u8) -> (&'static str, &'static str) {
    GROUPS.get(usize::from(group)).copied().unwrap_or(("服装", "Clothing"))
}
fn group(gender: Option<u8>, category: u8) -> Option<&'static [usize]> {
    catalog().groups.get(usize::from(gender?))?.get(usize::from(category)).map(Vec::as_slice)
}
pub(super) fn catalog_count(gender: Option<u8>, category: u8) -> usize {
    group(gender, category).map_or(0, <[usize]>::len)
}
pub(super) fn catalog_index(gender: Option<u8>, category: u8, i: usize) -> Option<usize> {
    group(gender, category)?.get(i).copied()
}
pub(super) fn catalog_key(i: usize) -> Option<(u32, u32)> {
    Some(catalog().items.get(i)?.key)
}
pub(super) fn catalog_find(key: (u32, u32)) -> Option<usize> {
    catalog().items.iter().position(|p| p.key == key)
}
pub(super) fn catalog_name(i: usize, english: bool) -> Option<String> {
    let p = catalog().items.get(i)?;
    let (zh, en) = category_title(p.group);
    let label = if english { en } else { zh };
    Some(if p.key.1 == 0 {
        format!("{label} · {:08X}", p.key.0)
    } else {
        format!("{label} · {:08X}/{:08X}", p.key.1, p.key.0)
    })
}

#[derive(Default, Debug, PartialEq)]
pub(super) struct Library(BTreeMap<u64, Vec<Piece>>);
fn library_path() -> Option<std::path::PathBuf> {
    path().map(|p| p.with_file_name(FILE))
}
impl Library {
    pub(super) fn load() -> Self {
        library_path().and_then(|p| Self::read(&p).ok()).unwrap_or_default()
    }
    fn read(file: &Path) -> io::Result<Self> {
        match fs::read_to_string(file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
            Ok(text) => Self::parse(&text).ok_or_else(|| io::ErrorKind::InvalidData.into()),
        }
    }
    fn parse(text: &str) -> Option<Self> {
        let mut lines = text.trim_start_matches('\u{feff}').lines();
        if lines.next() != Some(HEADER) {
            return None;
        }
        let mut rows = BTreeMap::new();
        for line in lines {
            let (model, raw) = line.split_once('\t')?;
            let model = hex64(model)?;
            let mut parts = Vec::new();
            for row in raw.split(',') {
                let mut f = row.split(':');
                let (category, item, lo, hi) =
                    (hex32(f.next()?)?, hex32(f.next()?)?, hex64(f.next()?)?, hex32(f.next()?)?);
                let p = Piece { lo, hi, category, item, pad: 0 };
                if item == 0
                    || !catalog().parts.contains_key(&category)
                    || ((lo != 0 || hi != 0) && !p.keyed())
                    || f.next().is_some()
                    || parts.contains(&p)
                    || parts.len() == LIMIT
                {
                    return None;
                }
                parts.push(p);
            }
            parts.sort_unstable();
            if model == 0 || rows.insert(model, parts).is_some() {
                return None;
            }
        }
        Some(Self(rows))
    }
    fn update(file: &Path, model: u64, parts: Option<Vec<Piece>>) -> io::Result<Self> {
        let current = Self::read(file)?;
        let mut next = Self(current.0.clone());
        if let Some(parts) = parts {
            next.0.insert(model, parts);
        } else {
            next.0.remove(&model);
        }
        if next == current {
            return Ok(next);
        }
        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        let mut f = fs::File::create_new(&tmp)?;
        let result = (|| {
            writeln!(f, "{HEADER}")?;
            for (model, parts) in &next.0 {
                write!(f, "{model:016X}\t")?;
                for (i, p) in parts.iter().enumerate() {
                    if i > 0 {
                        write!(f, ",")?;
                    }
                    write!(f, "{:08X}:{:08X}:{:016X}:{:08X}", p.category, p.item, p.lo, p.hi)?;
                }
                writeln!(f)?;
            }
            f.sync_all()?;
            drop(f);
            if current != Self::read(file)? {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            fs::rename(&tmp, file)
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result.map(|()| next)
    }
    pub(super) fn has(&self, model: u64) -> bool {
        self.0.contains_key(&model)
    }
    pub(super) fn capture(&mut self, base: usize, handle: u32, model: u64) -> io::Result<bool> {
        let Some(mut parts) = worn(base, Actor::new(handle, model)) else { return Ok(false) };
        if !recordable(&mut parts) {
            return Ok(false);
        }
        *self = Self::update(&library_path().ok_or(io::ErrorKind::NotFound)?, model, Some(parts))?;
        Ok(true)
    }
    pub(super) fn remove(&mut self, model: u64) -> io::Result<()> {
        if !self.has(model) {
            return Ok(());
        }
        *self = Self::update(&library_path().ok_or(io::ErrorKind::NotFound)?, model, None)?;
        Ok(())
    }
    pub(super) fn job(&self, model: u64) -> Option<Restore> {
        Some(Restore(RestoreKind::Pieces(PiecesRestore {
            wanted: self.0.get(&model)?.clone(),
            began: None,
            previous: None,
            attempted: None,
        })))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StockLook {
    look_lo: u64,
    look_hi: u32,
    index: u32,
    hat: Piece,
}
#[derive(Default)]
pub(super) struct StockLibrary(BTreeMap<u64, StockLook>);
impl StockLibrary {
    pub(super) fn load() -> Self {
        let Some(file) = path().map(|p| p.with_file_name(STOCK_FILE)) else { return Self::default() };
        let loaded = match fs::read_to_string(file) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Self::default(),
            Err(e) => Err(e),
            Ok(text) => Self::parse(&text).ok_or_else(|| io::ErrorKind::InvalidData.into()),
        };
        loaded.unwrap_or_else(|error| {
            tracing::warn!(kind = ?error.kind(), "mandymenu: invalid NPC stock looks");
            Self::default()
        })
    }

    fn parse(text: &str) -> Option<Self> {
        let mut lines = text.trim_start_matches('\u{feff}').lines();
        if lines.next() != Some(STOCK_HEADER) {
            return None;
        }
        let mut rows = BTreeMap::new();
        for line in lines {
            let mut fields = line.split('\t');
            let model = hex64(fields.next()?)?;
            let look_lo = hex64(fields.next()?)?;
            let look_hi = hex32(fields.next()?)?;
            let index = fields.next()?;
            if index.is_empty() || !index.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let index = index.parse::<u32>().ok()?;
            let lo = hex64(fields.next()?)?;
            let hi = hex32(fields.next()?)?;
            let hat = Piece { lo, hi, category: HATS, item: lo as u32, pad: 0 };
            if fields.next().is_some()
                || model == 0
                || look_lo as u32 == 0
                || look_lo >> 32 == 0
                || look_hi & !0x0002_0010 != 0xFF01_0404
                || index >= 64
                || !hat.keyed()
                || hat.lo >> 32 == 0
                || hat.hi & !0x10 != 0xFF0F_0401
                || rows.insert(model, StockLook { look_lo, look_hi, index, hat }).is_some()
            {
                return None;
            }
        }
        Some(Self(rows))
    }

    pub(super) fn has(&self, model: u64) -> bool {
        self.0.contains_key(&model)
    }

    pub(super) fn job(&self, model: u64) -> Option<Restore> {
        Some(Restore(RestoreKind::Stock(StockRestore {
            look: *self.0.get(&model)?,
            began: None,
            previous: None,
            submitted: None,
            matched: false,
            receipt: None,
        })))
    }
}

/// 当前记录可复用的外观数据。只持有模型相关的部件或已保存的原版外观，
/// 不持有场景句柄，也不在读取时写入收藏。
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Appearance(AppearanceData);

#[derive(Clone, Debug, Eq, PartialEq)]
enum AppearanceData {
    Pieces(Vec<Piece>),
    Stock(StockLook),
}

impl Appearance {
    pub(super) fn capture(base: usize, handle: u32, model: u64) -> Option<Self> {
        let (mut parts, read_count) = worn_with_count(base, Actor::new(handle, model))?;
        // 空部件槽不代表缺失的服饰；非空而无法记录的部件则不视为完整读数。
        parts.retain(|p| p.item != 0);
        let count = parts.len();
        if read_count >= LIMIT || !recordable(&mut parts) || parts.len() != count {
            return None;
        }
        Some(Self(AppearanceData::Pieces(parts)))
    }

    pub(super) fn saved(model: u64, pieces: &Library, stock: &StockLibrary) -> Option<Self> {
        if let Some(parts) = pieces.0.get(&model) {
            return Some(Self(AppearanceData::Pieces(parts.clone())));
        }
        stock.0.get(&model).copied().map(|look| Self(AppearanceData::Stock(look)))
    }

    pub(super) fn encode(&self) -> String {
        match &self.0 {
            AppearanceData::Pieces(parts) => {
                let values = parts.iter().map(|p| format!("{:08X}:{:08X}:{:016X}:{:08X}", p.category, p.item, p.lo, p.hi))
                    .collect::<Vec<_>>().join(",");
                format!("P:{values}")
            }
            AppearanceData::Stock(look) => format!("S:{:016X}:{:08X}:{}:{:016X}:{:08X}",
                look.look_lo, look.look_hi, look.index, look.hat.lo, look.hat.hi),
        }
    }

    pub(super) fn decode(model: u64, text: &str) -> Option<Self> {
        let (kind, data) = text.split_once(':')?;
        match kind {
            "P" => {
                let library = Library::parse(&format!("{HEADER}\n{model:016X}\t{data}\n"))?;
                library.0.get(&model).cloned().map(|p| Self(AppearanceData::Pieces(p)))
            }
            "S" => {
                let columns = data.replace(':', "\t");
                let library = StockLibrary::parse(&format!("{STOCK_HEADER}\n{model:016X}\t{columns}\n"))?;
                library.0.get(&model).copied().map(|look| Self(AppearanceData::Stock(look)))
            }
            _ => None,
        }
    }

    pub(super) fn job(&self) -> Restore {
        Restore(match &self.0 {
            AppearanceData::Pieces(parts) => RestoreKind::Pieces(PiecesRestore {
                wanted: parts.clone(),
                began: None,
                previous: None,
                attempted: None,
            }),
            AppearanceData::Stock(look) => RestoreKind::Stock(StockRestore {
                look: *look,
                began: None,
                previous: None,
                submitted: None,
                matched: false,
                receipt: None,
            }),
        })
    }
}

fn recordable(parts: &mut Vec<Piece>) -> bool {
    parts.retain(|p| p.item != 0 && catalog().parts.contains_key(&p.category));
    parts.iter().any(|p| p.keyed())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ChangePart {
    Match,
    Equip(Piece),
    Remove(Piece),
    Partial,
}
fn difference(wanted: &[Piece], observed: &[Piece]) -> ChangePart {
    if let Some(&p) = wanted.iter().find(|p| p.keyed() && !p.worn(observed)) {
        return ChangePart::Equip(p);
    }
    // 只清理多出来的已知帽子或眼镜，其余部件由游戏根据实际的穿戴规则替换。
    if let Some(&p) = observed.iter().find(|&&p| {
        p.keyed()
            && catalog().parts.get(&p.category) == Some(&true)
            && !wanted.iter().any(|w| w.item == p.item || w.matches(p))
    }) {
        return ChangePart::Remove(p);
    }
    if wanted.iter().any(|p| !p.worn(observed))
        || observed.iter().any(|&p| {
            p.item != 0 && catalog().parts.contains_key(&p.category) && !wanted.iter().any(|w| w.matches(p))
        })
    {
        return ChangePart::Partial;
    }
    ChangePart::Match
}
struct PiecesRestore {
    wanted: Vec<Piece>,
    began: Option<Instant>,
    previous: Option<Instant>,
    attempted: Option<(ChangePart, Instant)>,
}
impl PiecesRestore {
    fn step(&mut self, base: usize, handle: u32, model: u64, now: Instant) -> Option<bool> {
        if now.duration_since(*self.began.get_or_insert(now)) >= WAIT {
            return Some(false);
        }
        if self.previous.is_some_and(|p| now.duration_since(p) < POLL) {
            return None;
        }
        self.previous = Some(now);
        let actor = Actor::new(handle, model);
        let diff = difference(&self.wanted, &worn(base, actor)?);
        let (part, remove) = match diff {
            ChangePart::Match => return Some(true),
            ChangePart::Partial => return Some(false),
            ChangePart::Equip(p) => (p, false),
            ChangePart::Remove(p) => (p, true),
        };
        if self.attempted.is_some_and(|(a, t)| a == diff && now.duration_since(t) < Duration::from_millis(750))
        {
            return None;
        }
        // SAFETY: 原生接口按完整句柄和模型验证对象，穿戴结果需要后续读取确认。
        let result = unsafe {
            if remove {
                mandy_v22_take_piece(base, &actor, &part)
            } else {
                mandy_v22_put_piece(base, &actor, &part, 0)
            }
        };
        if result == 1 {
            self.attempted = Some((diff, now));
        }
        (result < 0).then_some(false)
    }
}

struct StockRestore {
    look: StockLook,
    began: Option<Instant>,
    previous: Option<Instant>,
    submitted: Option<Instant>,
    matched: bool,
    receipt: Option<npc::StockReceipt>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StockReadback {
    Wait,
    Equip,
    Confirmed,
}
impl StockRestore {
    fn observe(&mut self, status: i32) -> StockReadback {
        let previous_match = std::mem::replace(&mut self.matched, status == 2);
        match status {
            2 if previous_match => StockReadback::Confirmed,
            1 => StockReadback::Equip,
            _ => StockReadback::Wait,
        }
    }
    fn step(&mut self, base: usize, actor: Actor, now: Instant) -> Option<bool> {
        if now.duration_since(*self.began.get_or_insert(now)) >= WAIT {
            return Some(false);
        }
        if self.previous.is_some_and(|p| now.duration_since(p) < POLL) {
            return None;
        }
        self.previous = Some(now);
        let StockLook { look_lo, look_hi, hat, .. } = self.look;
        // SAFETY: 原生接口在游戏锁内复核句柄、模型、原版套装键及实际穿戴的帽子。
        let status = unsafe { mandy_v22_stock_probe(base, &actor, look_lo, look_hi, hat.lo, hat.hi) };
        match self.observe(status) {
            StockReadback::Wait => return None,
            StockReadback::Confirmed => return Some(true),
            StockReadback::Equip => {
                if self.submitted.is_some_and(|t| now.duration_since(t) < Duration::from_millis(750)) {
                    return None;
                }
            }
        }
        // SAFETY: 仅补刚生成且已复核所用原版套装的角色，穿戴需由后续读取确认。
        let result = unsafe { mandy_v22_put_piece(base, &actor, &hat, 0) };
        if result > 0 {
            self.submitted = Some(now);
        }
        (result < 0).then_some(false)
    }
}

enum RestoreKind {
    Pieces(PiecesRestore),
    Stock(StockRestore),
}
pub(in super::super) struct Restore(RestoreKind);
impl Restore {
    pub(super) fn spawn_look(&self, base: usize, model: u64) -> Result<Option<(u64, u32)>, i32> {
        let RestoreKind::Stock(job) = &self.0 else { return Ok(None) };
        let StockLook { look_lo, look_hi, index, .. } = job.look;
        // SAFETY: 原生接口在游戏锁内按当前映像、模型及索引核对原版外观。
        let status = unsafe { mandy_v22_stock_bank(base, model, index, look_lo, look_hi) };
        if status != 1 {
            return Err(status);
        }
        Ok(Some((look_lo, look_hi)))
    }

    pub(super) unsafe fn make_actor(
        &mut self,
        base: usize,
        model_value: u32,
        spot: [f32; 3],
        look: Option<(u64, u32)>,
    ) -> Result<u32, String> {
        let RestoreKind::Stock(job) = &mut self.0 else {
            // SAFETY: 普通收藏继续使用已经校验的模型和原有生成路径。
            return unsafe { make_at(base, model_value, None, spot, look) };
        };
        let look = look.ok_or_else(|| "THE GAME WOULD NOT MAKE IT".to_owned())?;
        // SAFETY: stock 记录在同一游戏锁内通过了原版银行和生成回调的完整性校验。
        let receipt = unsafe { npc::StockReceipt::start(base, model_value, spot, look) }?;
        let request = receipt.request;
        job.receipt = Some(receipt);
        Ok(request)
    }

    pub(super) fn stock_spawn(&self) -> Option<Result<Option<npc::SpawnedStock>, ()>> {
        match &self.0 {
            RestoreKind::Pieces(_) => None,
            RestoreKind::Stock(job) => Some(job.receipt.as_ref().ok_or(()).and_then(npc::StockReceipt::spawned)),
        }
    }

    pub(super) fn step(&mut self, base: usize, handle: u32, model: u64, now: Instant) -> Option<bool> {
        match &mut self.0 {
            RestoreKind::Pieces(job) => job.step(base, handle, model, now),
            RestoreKind::Stock(job) => job.step(base, Actor::new(handle, model), now),
        }
    }
}

#[derive(Default)]
pub(super) struct Job(Option<Pending>);
struct Pending {
    actor: Actor,
    change: Wear,
    since: Instant,
    next: Instant,
    submitted: bool,
}
enum Wear {
    Item(Piece),
    Look { index: u32, key: u64, prior: Vec<Piece> },
}

fn read_actor(st: &mut State, base: usize, details: bool) -> Option<Actor> {
    let actor = current(base);
    let m = &mut st.v3;
    m.body_actor =
        actor.and_then(|a| PROTAGONISTS.iter().position(|&model| model == a.model).map(|index| index as u8));
    let loaded = actor.is_some() && ready(base);
    if m.wardrobe_ready != loaded {
        m.wardrobe_ready = loaded;
        m.revise();
    }
    let Some(actor) = actor.filter(|_| loaded) else {
        m.looks.clear();
        m.looks_model = 0;
        m.clothes_gender = None;
        return None;
    };
    if details && (m.looks_model != actor.model || m.clothes_gender.is_none()) {
        m.looks.clear();
        // SAFETY: 模型和部件键均由已校验接口读取，失配时返回空列表。
        unsafe {
            m.clothes_gender = u8::try_from(mandy_v22_gender(base, &actor)).ok().filter(|&g| g <= 1);
            for i in 0..64 {
                let mut key = 0;
                if mandy_v22_look_key(base, &actor, i, &mut key) != 1 || key == 0 {
                    break;
                }
                m.looks.push(((key >> 32) as u32, key as u32));
            }
        }
        m.looks_model = actor.model;
        m.revise();
    }
    Some(actor)
}
pub(super) fn refresh(st: &mut State, base: usize) {
    read_actor(st, base, true);
}

pub(super) fn run(st: &mut State, base: usize, op: scene::Op) -> Option<Choice> {
    let shown = st.v3.looks_model;
    let actor = read_actor(st, base, true);
    let m = &mut st.v3;
    let Some(actor) = actor else {
        m.notice("当前角色的衣柜未就绪", "Current wardrobe is not ready");
        return None;
    };
    if m.appearance.0.is_some() {
        m.notice("正在处理上一项换装", "An outfit change is in progress");
        return None;
    }
    let change = match op {
        scene::Op::Look(i) if shown == actor.model => {
            m.looks.get(i).zip(worn(base, actor)).map(|(&(pack, id), prior)| Wear::Look {
                index: i as u32,
                key: (u64::from(pack) << 32) | u64::from(id),
                prior,
            })
        }
        scene::Op::Wear(i) => catalog().items.get(i).and_then(|item| {
            if item.gender != 0 && m.clothes_gender.map(|g| g + 1) != Some(item.gender) {
                return None;
            }
            let mut piece = Piece::default();
            // SAFETY: 当前角色专用的部件键由游戏生成。
            let ok = unsafe { mandy_v22_build_piece(base, &actor, item.key.0, item.key.1, &mut piece) } == 1;
            (ok && piece.keyed()).then_some(Wear::Item(piece))
        }),
        _ => None,
    };
    if let Some(change) = change {
        let now = Instant::now();
        m.appearance.0 = Some(Pending { actor, change, since: now, next: now, submitted: false });
        m.notice("正在载入外观", "Loading appearance");
    } else {
        m.notice("当前角色无法使用这套外观", "Appearance unavailable for this character");
    }
    None
}

pub(super) fn tick(st: &mut State, base: usize) {
    let now = Instant::now();
    if st.v3.appearance.0.is_none() && (!st.open || st.v3.nav.category != Some(1) && !st.v3.f4.needs_character()) {
        return;
    }
    if st.v3.appearance_polled.is_some_and(|last| now.duration_since(last) < POLL) {
        return;
    }
    st.v3.appearance_polled = Some(now);
    let details = st.open
        && matches!(
            st.v3.nav.view,
            View::Extra(
                ExtraPage::Wardrobe | ExtraPage::ModelLooks | ExtraPage::Clothing | ExtraPage::ClothesGroup(_),
                _
            )
        );
    let actor = read_actor(st, base, details);
    let m = &mut st.v3;
    let Some(mut job) = m.appearance.0.take() else { return };
    if actor != Some(job.actor) {
        m.notice(
            "角色已变化或衣柜暂不可用，换装结束",
            "Outfit change ended. Character or wardrobe unavailable",
        );
        return;
    }
    if now.duration_since(job.since) >= WAIT {
        m.notice("游戏未确认外观变更", "The game did not confirm an appearance change");
        return;
    }
    if now >= job.next {
        job.next = now + POLL;
        if let Some(parts) = worn(base, job.actor) {
            let applied = match &job.change {
                Wear::Item(p) => p.worn(&parts),
                Wear::Look { prior, .. } => job.submitted && *prior != parts,
            };
            if applied {
                m.notice("外观已应用", "Appearance applied");
                return;
            }
        }
        if !job.submitted {
            // SAFETY: 操作角色稳定，桥接再次复核句柄与模型。
            let status = unsafe {
                match &job.change {
                    Wear::Item(p) => mandy_v22_put_piece(base, &job.actor, p, 1),
                    Wear::Look { index, key, .. } => mandy_v22_put_look(base, &job.actor, *index, *key),
                }
            };
            if status < 0 {
                m.notice("游戏拒绝了这件部件或外观", "The game rejected this piece or look");
                return;
            }
            job.submitted = status == 1;
        }
    }
    m.appearance.0 = Some(job);
}

#[cfg(test)]
mod tests {
    use super::*;
    const HAT: u32 = 0x9925_C067;
    const HAIR: u32 = 0x864B_03AE;
    fn part(category: u32, item: u32) -> Piece {
        Piece { category, item, lo: 0xAB00_0000_0000_0000 | u64::from(item), hi: 0xFF0F_0001, pad: 0 }
    }
    const STOCK_ROW: &str = "0000000000000001\t0000000200000003\tFF010404\t28\t0000000500000006\tFF0F0401";

    #[test]
    fn stock_sidecar_preserves_native_keys_and_rejects_invalid_records() {
        let input = |row: &str| format!("{STOCK_HEADER}\r\n{row}\r\n");
        let lib = StockLibrary::parse(&input(STOCK_ROW)).unwrap();
        let entry = lib.0[&1];
        assert_eq!((entry.look_lo, entry.look_hi, entry.index), (0x0000_0002_0000_0003, 0xFF01_0404, 28));
        assert_eq!((entry.hat.lo, entry.hat.hi, entry.hat.category), (0x0000_0005_0000_0006, 0xFF0F_0401, HATS));
        assert!(lib.job(2).is_none());
        for invalid in [
            STOCK_ROW.replace("FF010404", "FF010403"),
            STOCK_ROW.replace("FF0F0401", "FF0F0404"),
            STOCK_ROW.replace("\t28\t", "\t64\t"),
            format!("{STOCK_ROW}\n{STOCK_ROW}"),
            format!("{STOCK_ROW}\tunexpected"),
        ] {
            assert!(StockLibrary::parse(&input(&invalid)).is_none(), "{invalid}");
        }
    }

    #[test]
    fn stock_readback_equips_only_after_stock_match_and_confirms_twice() {
        let lib = StockLibrary::parse(&format!("{STOCK_HEADER}\n{STOCK_ROW}\n")).unwrap();
        let Restore(RestoreKind::Stock(mut job)) = lib.job(1).unwrap() else { panic!("原版外观作业缺失") };
        assert_eq!(job.observe(-1), StockReadback::Wait);
        assert_eq!(job.observe(0), StockReadback::Wait);
        assert_eq!(job.observe(1), StockReadback::Equip);
        assert_eq!(job.observe(2), StockReadback::Wait);
        assert_eq!(job.observe(0), StockReadback::Wait);
        assert_eq!(job.observe(2), StockReadback::Wait);
        assert_eq!(job.observe(2), StockReadback::Confirmed);
    }

    #[test]
    fn appearance_checks_pack_and_cleans_only_known_accessories() {
        let hair = part(HAIR, 1);
        let other = Piece { lo: hair.lo ^ (1 << 48), ..hair };
        let hat = part(HAT, 2);
        let body = part(0x3459_6CE1, 3);
        assert_eq!(difference(&[hair], &[other, body]), ChangePart::Equip(hair));
        assert_eq!(difference(&[hair], &[hair, hat, body]), ChangePart::Remove(hat));
        assert_eq!(difference(&[hair], &[hair, body]), ChangePart::Match);
        assert_eq!(difference(&[hair], &[hair, part(HAIR, 9)]), ChangePart::Partial);
    }
    #[test]
    fn roundtrip_and_malformed_file_keeps_user_data() {
        let folder = std::env::temp_dir().join(format!("mandymenu-appearance-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join(FILE);
        let mut complete = vec![part(HAIR, 1)];
        assert!(recordable(&mut complete));
        let lib = Library::update(&file, 0x1234, Some(complete)).unwrap();
        let mut busy = vec![Piece { lo: 0, hi: 0, ..part(HAIR, 2) }];
        assert!(!recordable(&mut busy), "读取中途的部件不可覆盖现有收藏");
        assert!(lib.has(0x1234));
        assert_eq!(Library::read(&file).unwrap(), lib);
        assert!(
            Library::parse(&format!(
                "{HEADER}\n0000000000001234\t864B03AE:00000001:AB0000000000000F:FF0F0001\n"
            ))
            .is_none()
        );
        fs::write(&file, b"manual edit").unwrap();
        assert!(Library::update(&file, 0x1234, None).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"manual edit");
        fs::remove_file(&file).unwrap();
        fs::remove_dir(&folder).unwrap();
    }
    #[test]
    fn catalog_supports_each_group_for_each_gender() {
        assert!(catalog().items.len() > 1000);
        for gender in 0..2 {
            for cat in 0..GROUPS.len() as u8 {
                let entries = group(Some(gender), cat).unwrap();
                assert!(!entries.is_empty(), "{gender} {cat}");
                assert!(entries.iter().all(|&i| catalog_key(i).and_then(catalog_find) == Some(i)));
            }
        }
    }
}
