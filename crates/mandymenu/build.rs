// The system xinput1_4.dll's ordinal-only exports, so that this DLL can stand
// in for it beside victory.exe (src/xinput.rs forwards every one).
fn main() {
    println!("cargo:rustc-cfg=mandy_v3");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        cc::Build::new().cpp(true).static_crt(true).flag("/utf-8").file("src/gameplay_v32.cpp")
            .file("src/catalog_v341.cpp")
            .file("src/police_hud_hdr.cpp")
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
    println!("cargo:rerun-if-changed=src/gameplay_police_crews_v261.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_police_dismiss_v11.hpp");
    println!("cargo:rerun-if-changed=src/police_hud_hdr.cpp");
    println!("cargo:rerun-if-changed=src/gameplay_explosion.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_checkpoint.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_player_wanted.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_body_v22.hpp");
    println!("cargo:rerun-if-changed=src/gameplay_wardrobe_v22.hpp");
    println!("cargo:rerun-if-changed=src/npc_projection.hpp");
    println!("cargo:rerun-if-changed=src/catalog_v341.cpp");
}
