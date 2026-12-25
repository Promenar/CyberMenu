// The system xinput1_4.dll's ordinal-only exports, so that this DLL can stand
// in for it beside victory.exe (src/xinput.rs forwards every one).
fn main() {
    println!("cargo:rustc-cfg=mandy_v3");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        cc::Build::new().cpp(true).static_crt(true).flag("/utf-8").file("src/gameplay_v32.cpp")
            .file("src/catalog_v341.cpp")
            .file("src/police_hud_hdr.cpp")
            .file("src/esp_hud_d2d.cpp")
            .file("src/menu_d2d.cpp")
            .compile("mandymenu_gameplay_v32");
        for ordinal in [100, 101, 102, 103, 104, 108] {
            println!("cargo:rustc-cdylib-link-arg=/EXPORT:XInputOrdinal{ordinal}=mandymenu_xinput_{ordinal},@{ordinal},NONAME");
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/gameplay_v32.cpp");
    println!("cargo:rerun-if-changed=src/gameplay_ammo_refill.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_waypoint.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_noclip.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_buckme.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_driving.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_scene_v22.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_police_v24.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_police_observation.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_police_rapid_v11.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_police_direct_v12.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_police_direct_vehicle_v12.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_police_direct_ped_v12.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_police_identity_v11.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_police_crews_v261.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_police_dismiss_v11.hpp");
    println!("cargo:rerun-if-changed=src/police_hud_hdr.cpp");
    println!("cargo:rerun-if-changed=src/gameplay_explosion.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_checkpoint.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_mission_timer_v2.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_mission_timer_publish.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_player_wanted.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_body_v22.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_wardrobe_v22.hpp");
    println!("cargo:rerun-if-changed=src/npc_projection.hpp");
    println!("cargo:rerun-if-changed=src/esp_scan.hpp");
    println!("cargo:rerun-if-changed=src/v5_city_hashes.hpp");
    println!("cargo:rerun-if-changed=src/v5_phase1_world.hpp");
    println!("cargo:rerun-if-changed=src/v5_phase1_gps_loot.hpp");
    println!("cargo:rerun-if-changed=src/v5_phase2_veh_weapons.hpp");
    println!("cargo:rerun-if-changed=src/v5_phase3_tactical.hpp");
    println!("cargo:rerun-if-changed=src/v5_phase4_sandbox.hpp");
    println!("cargo:rerun-if-changed=src/v5_hud_d2d_ext.hpp");
    println!("cargo:rerun-if-changed=src/esp_hud_d2d.cpp");
    println!("cargo:rerun-if-changed=src/menu_d2d.cpp");
    println!("cargo:rerun-if-changed=src/gameplay_npc_fault_guard.hpp");
    println!("cargo:rerun-if-changed=src/catalog_v341.cpp");
}
