//! 行内快捷键用动作和对象身份保存。目录重排时重新查找，找不到时不执行。
use super::*;
use Entry::{Action as A, Existing as E, Npc as N, Scene as C, Setting as S};

const FIXED: &[(&str, Entry)] = &[
    ("swap_enabled", Entry::Swap(swap::Op::Enabled)),
    ("swap_places", Entry::Swap(swap::Op::Places)),
    ("swap_lucia_wardrobe", Entry::Swap(swap::Op::Wardrobe(0))),
    ("swap_jason_wardrobe", Entry::Swap(swap::Op::Wardrobe(1))),
    ("police_support", Entry::PoliceSupport),
    ("police_identity", Entry::PoliceIdentity),
    ("police_withdraw", Entry::PoliceWithdraw),
    ("police_dismiss", Entry::PoliceDismiss),
    (
        "explode_player",
        Entry::PlayerAction(task_actions::Op::Explosion),
    ),
    (
        "skip_checkpoint",
        Entry::PlayerAction(task_actions::Op::Skip),
    ),
    (
        "skip_mission",
        Entry::PlayerAction(task_actions::Op::PassMission),
    ),
    ("freeze_mission_timer", Entry::MissionTimer),
    ("never_wanted", E(Choice::NeverWanted)),
    ("wanted_up", E(Choice::WantedUp)),
    ("wanted_down", E(Choice::WantedDown)),
    ("become_nearest", E(Choice::BecomeNearest)),
    ("jason", E(Choice::BecomeProtagonist(PROTAGONISTS[0]))),
    ("lucia", E(Choice::BecomeProtagonist(PROTAGONISTS[1]))),
    ("mandy", E(Choice::MakeModel("cs_mandy", true))),
    ("spawn_mandy", E(Choice::MakeModel("cs_mandy", false))),
    ("mandy_mode", E(Choice::MandyMode(true))),
    ("clone_nearest", E(Choice::Clone(Cloned::Nearest))),
    ("clone_self", E(Choice::Clone(Cloned::Me))),
    ("last_actor", E(Choice::BecomeClone)),
    ("unlimited_stamina", S(Setting::UnlimitedStamina)),
    ("unlimited_focus", S(Setting::UnlimitedFocus)),
    ("vehicle_complete", S(Setting::VehicleComplete)),
    ("vehicle_power", S(Setting::VehiclePower)),
    ("unlimited_nitrous", S(Setting::UnlimitedNitrous)),
    ("tracker", A(Action::RemoveTracker)),
    ("traffic", S(Setting::Traffic)),
    ("pedestrians", S(Setting::Pedestrians)),
    ("npc_pick", N(npc::Op::Pick)),
    ("npc_copy", N(npc::Op::Copy)),
    ("npc_control", N(npc::Op::Control)),
    ("npc_keep", N(npc::Op::Keep)),
    ("forward", A(Action::ShortTeleport(ShortDirection::Forward))),
    ("back", A(Action::ShortTeleport(ShortDirection::Backward))),
    ("up", A(Action::ShortTeleport(ShortDirection::Up))),
    ("save_position", E(Choice::Go(Goal::Save))),
    ("saved_position", E(Choice::Go(Goal::Saved))),
    ("next_weather", A(Action::SetWeather(6))),
    ("weather_hold", C(scene::Op::WeatherHold)),
    ("door_lock", C(scene::Op::Doors)),
    ("hat_lock", C(scene::Op::Hat)),
    ("glasses_lock", C(scene::Op::Glasses)),
    ("body_hold", C(scene::Op::BodyHold)),
    ("hour_plus", E(Choice::HourBy(1))),
    ("hour_minus", E(Choice::HourBy(-1))),
    ("noon", E(Choice::HourAt(12))),
    ("midnight", E(Choice::HourAt(0))),
    ("camera", E(Choice::SwitchView)),
    ("weather_fix", E(Choice::WeatherFix(false))),
    ("esp_toggle", Entry::Esp(crate::esp_v1::EspOp::Toggle)),
    ("esp_scan_mode", Entry::Esp(crate::esp_v1::EspOp::ScanMode)),
    ("esp_focus_scale", Entry::Esp(crate::esp_v1::EspOp::FocusScale)),
    ("esp_scanner", Entry::Esp(crate::esp_v1::EspOp::ScannerToggle)),
    ("esp_scanner_hold", Entry::Esp(crate::esp_v1::EspOp::ScannerHold)),
    ("esp_blackwall", Entry::Esp(crate::esp_v1::EspOp::BlackwallCast)),
    ("esp_blackwall_filter", Entry::Esp(crate::esp_v1::EspOp::BlackwallFilter)),
    ("esp_cyberdeck", Entry::Esp(crate::esp_v1::EspOp::CyberdeckToggle)),
    ("esp_ram_infinite", Entry::Esp(crate::esp_v1::EspOp::CyberdeckToggle)),
    ("esp_parry_mode", Entry::Esp(crate::esp_v1::EspOp::ParryMode)),
    ("esp_target_scan", Entry::Esp(crate::esp_v1::EspOp::ScanMode)),
    ("esp_veh_dwell", Entry::Esp(crate::esp_v1::EspOp::VehicleDwell)),
    ("esp_snap", Entry::Esp(crate::esp_v1::EspOp::SnapRadius)),
    ("esp_anchor", Entry::Esp(crate::esp_v1::EspOp::Anchor)),
    ("esp_reticle_mode", Entry::Esp(crate::esp_v1::EspOp::ReticleMode)),
    ("esp_reticle", Entry::Esp(crate::esp_v1::EspOp::Reticle)),
    ("esp_npc_mode", Entry::Esp(crate::esp_v1::EspOp::NpcEsp)),
    ("esp_veh_mode", Entry::Esp(crate::esp_v1::EspOp::VehEsp)),
    ("esp_corpses", Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_SHOW_CORPSES))),
    ("esp_cones", Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_CONES))),
    ("esp_range", Entry::Esp(crate::esp_v1::EspOp::Range)),
    ("esp_sonar", Entry::Esp(crate::esp_v1::EspOp::SonarPulse)),
    ("esp_theme", Entry::Esp(crate::esp_v1::EspOp::Theme)),
    ("esp_cockpit", Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_COCKPIT))),
    ("esp_wings", Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_WINGS))),
    ("esp_world_bar", Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_WORLD_BAR))),
    ("esp_clear_toast", Entry::Esp(crate::esp_v1::EspOp::Layer(crate::esp_v1::LAYER_CLEAR_TOAST))),
    ("esp_opacity", Entry::Esp(crate::esp_v1::EspOp::Opacity)),
    ("esp_city_hack", Entry::V5(crate::v5_features::V5Op::CityHack)),
    ("esp_city_filter", Entry::V5(crate::v5_features::V5Op::CityFilter)),
    ("esp_sonar_loot", Entry::V5(crate::v5_features::V5Op::SonarLoot)),
    ("ar_gps_chevrons", Entry::V5(crate::v5_features::V5Op::ArGps)),
    ("x3gps_smart", Entry::V5(crate::v5_features::V5Op::X3Gps)),
    ("open_all_doors", Entry::V5(crate::v5_features::V5Op::OpenAllDoors)),
    ("sprint_indoors", Entry::V5(crate::v5_features::V5Op::SprintIndoors)),
    ("hotel_elevator_skip", Entry::V5(crate::v5_features::V5Op::HotelElevatorSkip)),
    ("open_carry", Entry::V5(crate::v5_features::V5Op::OpenCarry)),
    ("veh_strip_tracker", Entry::V5(crate::v5_features::V5Op::VehStripTracker)),
    ("veh_auto_strip", Entry::V5(crate::v5_features::V5Op::VehAutoStrip)),
    ("persistent_car_save", Entry::V5(crate::v5_features::V5Op::PersistentCarSave)),
    ("persistent_car_select", Entry::V5(crate::v5_features::V5Op::PersistentCarSelect)),
    ("persistent_set_slot", Entry::V5(crate::v5_features::V5Op::PersistentSetSlot)),
    ("persistent_car_remove", Entry::V5(crate::v5_features::V5Op::PersistentCarRemove)),
    ("dual_wield", Entry::V5(crate::v5_features::V5Op::DualWield)),
    ("driveby_any", Entry::V5(crate::v5_features::V5Op::DrivebyAny)),
    ("perfect_aim", Entry::V5(crate::v5_features::V5Op::PerfectAim)),
    ("dive_shoot", Entry::V5(crate::v5_features::V5Op::DiveShoot)),
    ("dive_style", Entry::V5(crate::v5_features::V5Op::DiveStyle)),
    ("dive_slomo", Entry::V5(crate::v5_features::V5Op::DiveSlomo)),
    ("dive_trigger", Entry::V5(crate::v5_features::V5Op::DiveTrigger)),
    ("hostage_shield", Entry::V5(crate::v5_features::V5Op::HostageShield)),
    ("hostage_trigger", Entry::V5(crate::v5_features::V5Op::HostageTrigger)),
    ("prone_restored", Entry::V5(crate::v5_features::V5Op::ProneRestored)),
    ("dir_movement", Entry::V5(crate::v5_features::V5Op::DirMovement)),
    ("euphoria_highfall", Entry::V5(crate::v5_features::V5Op::EuphoriaHighfall)),
    ("ragdoll_demand", Entry::V5(crate::v5_features::V5Op::RagdollDemand)),
    ("ragdoll_trigger", Entry::V5(crate::v5_features::V5Op::RagdollTrigger)),
    ("cyber_grapple", Entry::V5(crate::v5_features::V5Op::CyberGrapple)),
    ("grapple_fire_zip", Entry::V5(crate::v5_features::V5Op::GrappleFireZip)),
    ("grapple_fire_dual", Entry::V5(crate::v5_features::V5Op::GrappleFireDual)),
    ("cyber_superman", Entry::V5(crate::v5_features::V5Op::CyberSuperman)),
    ("superman_flight", Entry::V5(crate::v5_features::V5Op::SupermanFlight)),
    ("superman_grab_throw", Entry::V5(crate::v5_features::V5Op::SupermanGrabThrow)),
    ("cyber_heat_vision", Entry::V5(crate::v5_features::V5Op::CyberHeatVision)),
    ("superman_heat_fire", Entry::V5(crate::v5_features::V5Op::SupermanHeatFire)),
];
fn fixed(id: &str) -> Option<Entry> {
    hotkeys::IDS
        .iter()
        .position(|&s| s == id)
        .map(|i| SHORTCUTS[i].0)
        .or_else(|| FIXED.iter().find(|r| r.0 == id).map(|r| r.1))
}
fn hex(value: &str, len: usize) -> bool {
    value.len() == len && value.bytes().all(|b| b.is_ascii_hexdigit())
}
pub(super) fn valid_id(id: &str) -> bool {
    if fixed(id).is_some() || f4::unified_shortcut_valid(id) || f4::retired_shortcut_id(id) {
        return true;
    }
    let Some((name, arg)) = id.split_once('.') else {
        return false;
    };
    match name {
        "trainer" => trainer::entry_id(arg).is_some(),
        "gun" => gallery::f4_gun_valid(id),
        "cash" => arg.parse().is_ok_and(|v| CASH_AMOUNTS.contains(&v)),
        "bank" => arg.parse().is_ok_and(|v| CHECKING_AMOUNTS.contains(&v)),
        "vehicle" => {
            !arg.is_empty()
                && arg.len() <= 64
                && arg.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'_')
        }
        "outfit" => arg == "any" || hex(arg, 16),
        "weather" => arg.len() == 1 && arg.parse::<u8>().is_ok_and(|n| n <= 5),
        "body" => arg.len() == 1 && arg.parse::<u8>().is_ok_and(|n| n <= 4),
        "look" => hex(arg, 32),
        "wear" => hex(arg, 16),
        "spawn" | "control" => hex(arg, 16),
        "item" | "loadout" => hex(arg, 8),
        "place" => hex(arg, 24),
        _ => false,
    }
}
pub(super) fn id(st: &State, e: Entry) -> Option<String> {
    if let Some(i) = shortcut_index(e) {
        return Some(hotkeys::IDS[i].into());
    }
    if let Some((id, _)) = FIXED.iter().find(|r| r.1 == e) {
        return Some((*id).into());
    }
    let key = match e {
        Entry::Trainer("weather_rain") => "trainer.no_rain".into(),
        Entry::Trainer("waves") => "trainer.waves_next".into(),
        Entry::Trainer("sea_level") => "trainer.flood_next".into(),
        Entry::Trainer(key) => format!("trainer.{key}"),
        A(Action::SetWeather(n)) => format!("weather.{n}"),
        C(scene::Op::Body(n)) => format!("body.{n}"),
        C(scene::Op::Look(i)) => {
            let (pack, appearance) = st.v3.looks.get(i)?;
            format!("look.{:016X}{pack:08X}{appearance:08X}", st.v3.looks_model)
        }
        C(scene::Op::Wear(i)) => {
            let (item, pack) = avatar::catalog_key(i)?;
            format!("wear.{item:08X}{pack:08X}")
        }
        E(Choice::AddCash(n)) => format!("cash.{n}"),
        A(Action::CreditBuckMe(n)) => format!("bank.{n}"),
        A(Action::WeaponPreset(i)) => format!("loadout.{:08X}", LOADOUTS.get(i as usize)?.0),
        E(Choice::Spawn(i)) => format!("vehicle.{}", st.models.get(i)?.to_ascii_uppercase()),
        E(Choice::Give(i)) => format!("item.{:08X}", st.items.get(i)?.0),
        E(Choice::Go(Goal::Spot(p))) => {
            format!(
                "place.{:08X}{:08X}{:08X}",
                p[0].to_bits(),
                p[1].to_bits(),
                p[2].to_bits()
            )
        }
        E(Choice::MandyOutfit(i)) if i == st.outfits.len() && i > 0 => "outfit.any".into(),
        E(Choice::MandyOutfit(i)) => {
            let (pack, look) = st.outfits.get(i)?;
            format!("outfit.{pack:08X}{look:08X}")
        }
        N(npc::Op::Spawn(i, take)) => {
            format!(
                "{}.{:016X}",
                if take { "control" } else { "spawn" },
                st.v3.npc.model(i)?
            )
        }
        _ => return None,
    };
    valid_id(&key).then_some(key)
}

pub(super) fn resolve(st: &State, key: &str) -> Option<Entry> {
    if let Some(e) = fixed(key) {
        return Some(e);
    }
    let (name, arg) = key.split_once('.')?;
    match name {
        "trainer" => trainer::entry_id(match arg {
            "no_rain" => "weather_rain",
            "waves_next" => "waves",
            "flood_next" => "sea_level",
            _ => arg,
        }),
        "weather" if valid_id(key) => Some(A(Action::SetWeather(arg.parse().ok()?))),
        "body" if valid_id(key) => Some(C(scene::Op::Body(arg.parse().ok()?))),
        "look" => st
            .v3
            .looks
            .iter()
            .enumerate()
            .map(|(i, _)| C(scene::Op::Look(i)))
            .find(|&entry| id(st, entry).is_some_and(|id| id.eq_ignore_ascii_case(key))),
        "wear" if valid_id(key) => {
            let (item, pack) = arg.split_at(8);
            avatar::catalog_find((
                u32::from_str_radix(item, 16).ok()?,
                u32::from_str_radix(pack, 16).ok()?,
            ))
            .map(|i| C(scene::Op::Wear(i)))
        }
        "cash" => CASH_AMOUNTS
            .iter()
            .find(|&&n| Some(n) == arg.parse().ok())
            .map(|&n| E(Choice::AddCash(n))),
        "bank" => CHECKING_AMOUNTS
            .iter()
            .find(|&&n| Some(n) == arg.parse().ok())
            .map(|&n| A(Action::CreditBuckMe(n))),
        "vehicle" => st
            .models
            .iter()
            .position(|s| s.eq_ignore_ascii_case(arg))
            .map(|i| E(Choice::Spawn(i))),
        "item" | "loadout" => {
            let hash = u32::from_str_radix(arg, 16).ok()?;
            if name == "item" {
                st.items
                    .iter()
                    .position(|r| r.0 == hash)
                    .map(|i| E(Choice::Give(i)))
            } else {
                LOADOUTS
                    .iter()
                    .position(|r| r.0 == hash)
                    .map(|i| A(Action::WeaponPreset(i as u8)))
            }
        }
        "spawn" | "control" => {
            let hash = u64::from_str_radix(arg, 16).ok()?;
            if st.v3.f4.enabled && st.v3.npc.legacy_favorite(hash).is_none() {
                return None;
            }
            (0..st.v3.npc.count())
                .find(|&i| st.v3.npc.model(i) == Some(hash))
                .map(|i| N(npc::Op::Spawn(i, name == "control")))
        }
        "outfit" if !st.outfits.is_empty() => (0..=st.outfits.len())
            .map(|i| E(Choice::MandyOutfit(i)))
            .find(|&e| id(st, e).as_deref() == Some(key)),
        "place" => st
            .places
            .iter()
            .map(|p| E(Choice::Go(Goal::Spot(p.at))))
            .find(|&e| id(st, e).as_deref() == Some(key)),
        _ => None,
    }
}

pub(super) fn label(st: &State, i: usize) -> String {
    let m = &st.v3;
    if let Some(&(_, zh, en)) = SHORTCUTS.get(i) {
        return m.tr(zh, en).into();
    }
    let key = m.bindings.id(i);
    if let Some(label) = f4::unified_shortcut_label(st, key) {
        return label;
    }
    if let Some(label) = gallery::f4_gun(st, key) {
        return label;
    }
    let Some(e) = resolve(st, key) else {
        return key.into();
    };
    let raw = match e {
        E(Choice::BecomeProtagonist(h)) if h == PROTAGONISTS[0] => "JASON".into(),
        E(Choice::Spawn(i)) => vehicle_label(&st.models[i], m.prefs.english),
        E(Choice::Give(i)) => st.items[i].1.clone(),
        E(Choice::MandyOutfit(i)) => item(Screen::MandyOutfits, i, &list(st)).0,
        E(Choice::Go(Goal::Spot(p))) => st
            .places
            .iter()
            .find(|r| r.at == p)
            .map(|r| r.name.clone())
            .unwrap_or_default(),
        _ => String::new(),
    };
    let name = render_entry(st, raw, e).0.name;
    if let N(npc::Op::Spawn(i, _)) = e {
        if m.f4.enabled
            && let Some(favorite) = m
                .npc
                .model(i)
                .and_then(|model| m.npc.legacy_favorite(model))
        {
            return format!("{name} · {}", favorite.name);
        }
        return format!(
            "{name} · …{:08X}",
            m.npc.model(i).unwrap_or_default() as u32
        );
    }
    name
}

pub(super) fn execute(st: &mut State, base: usize, i: usize) -> Option<Choice> {
    let key = st.v3.bindings.id(i).to_owned();
    if f4::retired_shortcut_id(&key) { return None; }
    if f4::unified_shortcut_valid(&key) {
        f4::execute_unified_shortcut(st, base, &key);
        return None;
    }
    if gallery::f4_gun_valid(&key) {
        f4::open_gun(st, base, &key);
        return None;
    }
    // 原快捷键维持单次切换或循环。菜单行可直接选择定值。
    if matches!(
        key.as_str(),
        "trainer.no_rain" | "trainer.waves_next" | "trainer.flood_next"
    ) {
        return activate(st, base, trainer::entry_id(key.strip_prefix("trainer.")?)?);
    }
    if (key.starts_with("item.") || key.starts_with("loadout.")) && base != 0 {
        // SAFETY: 与物品页在相同线程重新读取当前游戏表，不依赖本次会话是否打开过物品页。
        let hashes = unsafe { give_table(base) };
        let fresh = named_items(&hashes, &st.item_names);
        if fresh != st.items {
            st.items = fresh;
            st.item_pages = item_pages(&st.items, &st.item_classifications);
            // 当前游戏目录变动时，旧分类的子页和名称索引不能跨目录继续使用。
            st.v3.weapons.clear();
            st.v3.parked[3] = None;
            if st.v3.nav.category == Some(3) {
                st.stack.truncate(1);
                st.v3.nav.enter(3);
                st.v3.top = 0;
                st.v3.free = false;
                st.v3.revise();
            }
        }
    }
    if key.starts_with("outfit.") && base != 0 {
        // SAFETY: 与打开服装菜单使用同一游戏线程。跨存档时按当前角色重新验证套装。
        st.outfits = unsafe { mandy_outfits(base) };
    }
    if key.starts_with("look.") || key.starts_with("wear.") || key.starts_with("body.") {
        avatar::refresh(st, base);
    }
    let Some(entry) = resolve(st, &key) else {
        st.v3
            .notice("绑定的目标当前不可用", "Shortcut target unavailable");
        return None;
    };
    if let Some((zh, en)) = context_block(st, entry) {
        st.v3.notice(zh, en);
        return None;
    }
    if let E(choice) = entry
        && blocked(&st.v3, choice)
    {
        let info = detail(&st.v3, choice, true);
        st.v3.notice(info.clone(), info);
        return None;
    }
    if let E(Choice::AddCash(amount)) = entry {
        if !st.open && st.v3.focused && crate::overlay::focused() && !crate::overlay::host_busy() {
            st.v3.gameplay.refresh_wallet(base);
            credit_cash(st, base, amount);
        }
        return None;
    }
    if let Some((value, opts)) = options(&st.v3, entry) {
        apply_value(&mut st.v3, entry, (value + 1) % opts.len());
        return None;
    }
    if entry == N(npc::Op::Pick) {
        if st.v3.f4.enabled {
            if !st.open {
                start_npc_quick(st);
            }
            return None;
        }
        st.open = true;
        section(st, base, 1);
        st.v3.toast_until = None;
    }
    activate(st, base, entry)
}
