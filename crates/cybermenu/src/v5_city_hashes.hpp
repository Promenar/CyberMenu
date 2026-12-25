// CyberMenu v5.0 Phase 1：城市基础设施 64 位模型哈希表（监控摄像头 / ATM / 防盗警报器）。
// 模型名称参考 MIT 授权的 abyssalcurse/Patchbay，哈希由本构建已验 MurmurHash3 x64_128 (seed 0) 生成并升序排列。
#pragma once

#include <cstddef>
#include <cstdint>

namespace v5_city {

constexpr std::uint8_t kKindCctv = 7u;
constexpr std::uint8_t kKindAtm = 8u;
constexpr std::uint8_t kKindAlarm = 9u;

struct FacilityEntry {
    std::uint64_t hash;
    std::uint8_t kind; // 7=CCTV, 8=ATM, 9=Alarm
    std::uint8_t sub;  // CCTV: 0=壁挂/吸顶, 1=立柱; ATM: 1=街头标准, 2=室内/得来速高额; Alarm: 0=面板
};

constexpr FacilityEntry kFacilities[] = {
    {0x032BC48A0B947B13ull, 9u, 0u}, // prop_am_alarm_keypad_01a
    {0x079C51C137F8B7AFull, 7u, 0u}, // prop_am_cctv_camera_09a
    {0x0851F3CE07336BD8ull, 7u, 0u}, // prop_am_cctv_camera_07c
    {0x08D148587BC7400Bull, 8u, 1u}, // prop_am_atm_05a
    {0x0DBB54B0E7CB4895ull, 7u, 0u}, // prop_am_cctv_camera_01a
    {0x0FA46FC64245AAC6ull, 7u, 1u}, // prop_am_cctv_pole_01a
    {0x12A9C71EF5A236F6ull, 8u, 1u}, // prop_am_atm_bankofliberty_01a
    {0x16A132DC4E40C690ull, 8u, 2u}, // prop_am_atm_int_06a
    {0x183998352D4368E9ull, 8u, 2u}, // prop_am_atm_drivethru_03a
    {0x1C2484B42B83ED39ull, 7u, 0u}, // prop_am_cctv_camera_12a
    {0x291C1A572E738170ull, 8u, 1u}, // prop_am_atm_05b
    {0x2B4C9BB29B6B2FD2ull, 7u, 0u}, // prop_am_cctv_camera_01b
    {0x2FB2CA84ED501FEEull, 7u, 0u}, // prop_am_cctv_camera_10a
    {0x3142D7F86EBD196Bull, 7u, 0u}, // prop_am_cctv_camera_03a
    {0x3922D4C307C838DFull, 7u, 0u}, // prop_am_cctv_camera_08a
    {0x3D07DC0EFCE084B5ull, 8u, 1u}, // prop_am_atm_lombank_01a
    {0x3D4289E7839C2653ull, 7u, 1u}, // prop_am_cctv_pole_06a
    {0x430205103BDA3F68ull, 8u, 1u}, // prop_am_atm_generic_02a
    {0x45E1093F7E8DE4EBull, 7u, 0u}, // prop_am_cctv_camprison_01a
    {0x4B8E332D11BCDE52ull, 7u, 0u}, // prop_am_cctv_camera_07b
    {0x5B3DFC4984BAF6AFull, 7u, 1u}, // prop_am_cctv_pole_02a
    {0x77075C152980E949ull, 8u, 1u}, // prop_am_atm_fleeca_02a
    {0x849CBA833C6842C1ull, 8u, 2u}, // prop_am_atm_int_mazebank_01a
    {0x8CCBFA66762A9277ull, 8u, 1u}, // prop_am_atm_shorefront_01a
    {0x8F05406F0830A899ull, 8u, 1u}, // prop_am_atm_fleeca_01a
    {0x8F4D00657C5FF577ull, 7u, 0u}, // prop_am_cctv_camera_07a
    {0x8F5E4E9FECD583E2ull, 8u, 1u}, // prop_am_atm_mazebank_01a
    {0x90EBB0E6D0ECE775ull, 8u, 1u}, // prop_am_atm_hobbsmilford_01a
    {0x9330962B0BF3814Cull, 8u, 1u}, // prop_am_atm_leonida_01a
    {0x95BAD0B92F794730ull, 7u, 1u}, // prop_am_cctv_pole_04a
    {0x9951CC9894F4B94Bull, 7u, 1u}, // prop_am_cctv_pole_03b
    {0xA106BF227F316DB5ull, 7u, 0u}, // prop_am_cctv_camera_04b
    {0xB04DC47D9F146A23ull, 8u, 1u}, // prop_am_atm_conv_01a
    {0xB1DBD8E135A8BA41ull, 8u, 2u}, // prop_am_atm_int_fleeca_01a
    {0xB4DF9120CD2E7343ull, 7u, 1u}, // prop_am_cctv_pole_07a
    {0xBE6C72B30FB3C7ADull, 8u, 1u}, // prop_am_atm_generic_01a
    {0xC2E5D41E2B2D89DCull, 8u, 2u}, // prop_am_atm_int_snb_01a
    {0xCD76466963152766ull, 7u, 0u}, // prop_am_cctv_camera_residential_01a
    {0xCE0955C4EDBF3B0Aull, 8u, 2u}, // prop_am_atm_int_lombank_01a
    {0xCFCD2FA09114D45Bull, 8u, 1u}, // prop_am_atm_heath_01a
    {0xDC384ECFA53C2EE8ull, 7u, 1u}, // prop_am_cctv_pole_03a
    {0xE3AE032C9DD1E87Full, 7u, 0u}, // prop_am_cctv_camera_02a
    {0xEC2A75F561AF78CBull, 8u, 1u}, // prop_am_atm_fircroft_01a
    {0xEC5FCEF29EDFCC56ull, 8u, 1u}, // prop_am_atm_03a
    {0xED0081B4F2435A9Dull, 7u, 0u}, // prop_am_cctv_camera_06a
    {0xEE8FE8CFE5E97DE5ull, 7u, 0u}, // prop_am_cctv_camera_05a
    {0xEFB39D51127C980Cull, 8u, 2u}, // prop_am_atm_int_bankofliberty_01a
    {0xF031198594174B3Bull, 7u, 0u}, // prop_am_cctv_camera_04a
    {0xF132DE70322B66ABull, 8u, 2u}, // prop_am_atm_int_shorefront_01a
    {0xFE7B62C0C593BF6Aull, 8u, 1u}, // prop_am_atm_bluecourt_01a
};

constexpr std::size_t kFacilityCount = sizeof(kFacilities) / sizeof(kFacilities[0]);

constexpr bool lookup(std::uint64_t hash, std::uint8_t& out_kind, std::uint8_t& out_sub) noexcept {
    std::size_t lo = 0;
    std::size_t hi = kFacilityCount;
    while (lo < hi) {
        const std::size_t mid = lo + (hi - lo) / 2;
        if (kFacilities[mid].hash < hash) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if (lo < kFacilityCount && kFacilities[lo].hash == hash) {
        out_kind = kFacilities[lo].kind;
        out_sub = kFacilities[lo].sub;
        return true;
    }
    return false;
}

constexpr bool passes_filter(std::uint8_t kind, std::uint32_t filter_mode) noexcept {
    // 0=全部设施, 1=仅监控与警报, 2=仅 ATM 与虹吸
    if (filter_mode == 1u) return kind == kKindCctv || kind == kKindAlarm;
    if (filter_mode == 2u) return kind == kKindAtm;
    return kind == kKindCctv || kind == kKindAtm || kind == kKindAlarm;
}

}  // namespace v5_city
