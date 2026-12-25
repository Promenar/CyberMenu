//! 武器型号与原发放配置分别索引，型号编号与配置编号独立使用。
use std::{collections::{HashMap, HashSet}, sync::LazyLock};

pub(super) const GROUPS: &[(&str, &str)] = &[
    ("全部", "All models"),
    ("手枪与左轮", "Pistols & revolvers"),
    ("冲锋枪", "Submachine guns"),
    ("霰弹枪", "Shotguns"),
    ("突击步枪", "Assault rifles"),
    ("战术步枪", "Tactical rifles"),
    ("狙击步枪", "Sniper rifles"),
    ("轻机枪", "Light machine guns"),
    ("发射器", "Launchers"),
    ("投掷物", "Throwables"),
    ("近战武器", "Melee weapons"),
    ("工具", "Tools"),
    ("补齐与新增", "Completed & new"),
];

pub(super) const SUPPLEMENTAL: usize = GROUPS.len() - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Existing,
    Completed,
    New,
}

#[derive(Debug)]
pub(super) struct Gun {
    pub kind: u32,
    pub zh: &'static str,
    pub en: &'static str,
    pub group: usize,
    pub mode: Mode,
    pub grants: Vec<Grant>,
}

impl Gun {
    pub fn in_group(&self, group: usize) -> bool {
        group == 0 || self.group == group || group == SUPPLEMENTAL && self.mode != Mode::Existing
    }
}

#[derive(Debug)]
pub(super) struct Grant {
    pub id: u32,
    pub count: usize,
    pub known: Vec<u32>,
}

impl Grant {
    pub fn set(&self) -> bool { self.count > 1 }
}

#[derive(Default)]
pub(super) struct Catalog {
    pub guns: Vec<Gun>,
    names: HashMap<u32, (&'static str, &'static str)>,
    grants: HashSet<u32>,
}

pub(super) static CATALOG: LazyLock<Catalog> =
    LazyLock::new(|| parse(include_str!("../data/catalog-guns-v21.tsv")));

impl Catalog {
    pub fn has_grant(&self, id: u32) -> bool { self.grants.contains(&id) }

    pub fn gun(&self, kind: u32) -> Option<&Gun> {
        self.guns.iter().find(|model| model.kind == kind)
    }

    pub fn other_parts(&self, model: u32, grant: &Grant, english: bool) -> String {
        let mut names: Vec<_> = grant.known.iter().copied().filter(|id| *id != model)
            .map(|id| self.names.get(&id).map_or_else(
                || format!("{id:08X}"),
                |&(zh, en)| (if english { en } else { zh }).to_owned(),
            ))
            .collect();
        let unknown = grant.count.saturating_sub(grant.known.len());
        if unknown != 0 {
            names.push(if english { format!("{unknown} unidentified") } else { format!("{unknown} 项尚未识别") });
        }
        names.join(if english { ", " } else { "、" })
    }
}

fn key(value: &str) -> Option<u32> {
    (value.len() == 8).then(|| u32::from_str_radix(value, 16).ok())
        .flatten().filter(|value| *value != 0)
}

fn parse(table: &'static str) -> Catalog {
    let mut catalog = Catalog::default();
    for line in table.lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        match fields.as_slice() {
            ["model", id, zh, en, family, mode] => {
                let (Some(kind), Some(group)) = (key(id), GROUPS.iter().position(|pair| pair.0 == *family)) else { continue };
                if group == 0 || group == SUPPLEMENTAL { continue; }
                let mode = match *mode {
                    "" => Mode::Existing,
                    "补齐" => Mode::Completed,
                    "新增" => Mode::New,
                    _ => continue,
                };
                if !zh.is_empty() && !en.is_empty() && catalog.gun(kind).is_none() {
                    catalog.guns.push(Gun { kind, zh, en, group, mode, grants: Vec::new() });
                    catalog.names.insert(kind, (zh, en));
                }
            }
            ["grant", kind, id, count, members] => {
                let (Some(kind), Some(id), Ok(count)) = (key(kind), key(id), count.parse::<usize>()) else { continue };
                let Some(known) = members.split(',').map(key).collect::<Option<Vec<_>>>() else { continue };
                if !(1..=32).contains(&count) || known.len() > count || !known.contains(&kind) { continue; }
                if let Some(gun) = catalog.guns.iter_mut().find(|gun| gun.kind == kind)
                    && !gun.grants.iter().any(|grant| grant.id == id)
                {
                    gun.grants.push(Grant { id, count, known });
                    catalog.grants.insert(id);
                }
            }
            ["label", kind, zh, en] => {
                if let Some(kind) = key(kind) && !zh.is_empty() && !en.is_empty() {
                    catalog.names.entry(kind).or_insert((zh, en));
                }
            }
            _ => {}
        }
    }
    catalog
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gun_catalog_v21_contains_the_approved_models_and_legacy_options() {
        let c = &*CATALOG;
        assert_eq!(c.guns.len(), 101);
        assert_eq!(c.guns.iter().filter(|gun| !gun.grants.is_empty()).count(), 41);
        assert_eq!(c.guns.iter().map(|gun| gun.grants.len()).sum::<usize>(), 276);
        assert_eq!(c.guns.iter().filter(|gun| gun.mode == Mode::Completed).count(), 11);
        assert_eq!(c.guns.iter().filter(|gun| gun.mode == Mode::New).count(), 2);
        assert_eq!(c.guns.iter().filter(|gun| gun.in_group(SUPPLEMENTAL)).count(), 13);
        for group in 1..SUPPLEMENTAL {
            assert!(c.guns.iter().any(|gun| gun.in_group(group)));
        }
        assert_eq!(c.gun(0x5875_B5DC).unwrap().grants.iter().filter(|g| !g.set()).count(), 23);
        assert_ne!(c.gun(0x5875_B5DC).unwrap().en, c.gun(0x58A6_DAA2).unwrap().en);
        let g = c.gun(0xF6A4_9C8C).unwrap();
        assert_eq!(g.grants[0].id, 0x0E6A_7DA7);
        assert!(c.other_parts(g.kind, &g.grants[0], true).contains("Schlamm DRX"));
    }
}
