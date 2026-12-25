// 体型控制结构来自 Kerosene Body Shape（MIT）。
// 体型存储链研究归功于 Modmee Character Editor、KLVS 和 Z-ROX。
// https://github.com/ACDevkit/Kerosene/blob/a4721fd9c3dfb6765d0f4fc1e4c337f1d3a93914/src/bodyshape.cpp
// 成对脂肪控制的正负方向及单向肌肉控制来自 SixNG 解码的动画预设资源。
// https://github.com/holdmysocks/SixNG/blob/master/crates/sixng-core/src/bodyshape.rs
namespace shape_v22 {
constexpr GameEntry resolve_shape_entity{0x04D9FA40, 0x818A846299872D1Dull};
constexpr GameEntry set_control{0x04F95310, 0xE63E734E085003CCull};
constexpr std::uint64_t protagonists[]{0xFBF1DAE41545B75Dull, 0x6B13B6B43F959856ull};

struct Axis { std::uint32_t more, less; bool muscle; };
constexpr Axis axes[]{
    {0xFBC18785, 0x47164EB7, false}, {0xEFC858C0, 0x74A5940E, false}, {0xB0C81E7F, 0x9FFEC641, false},
    {0x0978BF99, 0x596B89F1, false}, {0xB65F7951, 0x1D70BFC2, false}, {0x525A6395, 0x7636CA63, false},
    {0x4C92B04A, 0xB3925C52, false}, {0x6D8264CA, 0xFB039566, false}, {0xC8A41369, 0x5A7029E5, false},
    {0x722B3991, 0xE79422CF, false}, {0x334633C1, 0xEFC4DBFF, false}, {0x7E5F130B, 0x49C5AC98, false},
    {0xF8CA1901, 0, true}, {0x860A629A, 0, true}, {0xFC1AAED3, 0, true}, {0x9E37DC2E, 0, true},
    {0x798AA11F, 0, true}, {0xAB82DA7B, 0, true}, {0x37657A6B, 0, true}, {0xC0FD5915, 0, true},
    {0xA981E727, 0, true}, {0x33C4E1EA, 0, true}, {0x083E8443, 0, true}, {0x97D111CF, 0, true},
    {0x2267FEEB, 0, true}, {0x3F088CD7, 0, true},
};
constexpr std::size_t axis_count=sizeof(axes)/sizeof(axes[0]);
struct Preset { float fat, muscle; };
constexpr Preset shape_presets[]{{0.f,0.f},{-.45f,1.f},{0.f,.30f},{.80f,.15f},{-.65f,0.f}};
constexpr unsigned preset_for(std::uint64_t model, unsigned request) {
    return model == protagonists[0] ? request & 7u : model == protagonists[1] ? (request >> 3) & 7u : 0u;
}
constexpr bool close(float a, float b) { return a-b > -.001f && a-b < .001f; }

struct Knob {
    std::uint32_t id{};
    std::uint16_t slot{};
    float baseline{}, last{}, prior{};
    bool written{}, prior_written{};

    constexpr bool owns(float value) const {
        return (written && close(value, last)) || (prior_written && close(value, prior));
    }
    constexpr void attempt(float live, float value) {
        prior_written = owns(live);
        prior = live;
        written = true;
        last = value;
    }
};
struct Shape {
    ToggleTarget owner{};
    std::uint64_t model{};
    std::uintptr_t store{}, slots{};
    Knob axes[axis_count*2]{};
    ULONGLONG next{};
    std::uint32_t count{};
    unsigned applied{}, attempted{};
    bool faulted{};
} state{};

struct ControlView {
    std::uintptr_t store{}, list{}, frame{};
    std::uint32_t count{};

    constexpr bool same_layout(const Shape& current) const {
        return store == current.store && list == current.slots && count == current.count;
    }
    constexpr bool same_snapshot(const ControlView& current) const {
        return store == current.store && list == current.list && frame == current.frame && count == current.count;
    }
};

constexpr bool complete_pair(const Knob& more, const Knob& less) {
    return more.id && less.id && more.slot != less.slot;
}

// 各预设使用原生单值，正负只驱动一侧。先清对向槽，读回成功后才施加目标。
template<typename Apply>
bool apply_fat(float value, Knob& more, Knob& less, const Apply& apply) {
    if (!complete_pair(more, less)) return true;
    if (value < 0.f) return apply(more, 0.f) && apply(less, -value);
    return apply(less, 0.f) && apply(more, value);
}

constexpr Knob sampled_knob(std::uint32_t hash, std::uint16_t slot, float live, const Knob& prior) {
    const bool inherited = prior.id == hash && prior.owns(live);
    return {hash, slot, inherited ? prior.baseline : live, live, 0.f, inherited, false};
}

bool inherited_profile(const Shape& sampled, const Shape& prior) {
    unsigned matched = 0;
    bool changed_nonzero = false;
    for (std::size_t i=0; i<axis_count*2; ++i) {
        const auto& live = sampled.axes[i];
        const auto& old = prior.axes[i];
        if (!live.id || live.id != old.id || !old.written) continue;
        if (!old.owns(live.baseline)) return false;
        ++matched;
        changed_nonzero |= !close(live.baseline, 0.f) && !close(live.baseline, old.baseline);
    }
    return matched > 1 && changed_nonzero;
}

bool includes_owned_channels(const Shape& sampled, const Shape& prior) {
    for (std::size_t i=0; i<axis_count*2; ++i) {
        if (prior.axes[i].written && sampled.axes[i].id != prior.axes[i].id) return false;
    }
    return true;
}

bool valid_control_value(float value) {
    return std::isfinite(value) && value >= -.5f && value <= 1.5f;
}

std::uint64_t ped_model(std::uintptr_t ped) {
    std::uintptr_t meta=0;
    std::uint64_t key=0;
    if (ped && read_game_value(ped+0x20,meta) && meta) read_game_value(meta+0x60,key);
    return key;
}
std::uintptr_t component(std::uintptr_t obj, std::uint8_t kind) {
    if (!obj) return 0;
    for (unsigned candidate=0;candidate<6;++candidate) {
        std::uint8_t slot=0;
        if (!read_game_value(obj+0x18+6*kind+candidate,slot)) return 0;
        if (slot==0x1E) continue;
        std::uintptr_t value=0;
        if (slot<0x1E && read_game_value(obj+0xA0+8*slot,value)) return value;
        return 0;
    }
    return 0;
}
std::uintptr_t control_store(std::uintptr_t base, std::uint32_t handle) {
    std::uint8_t outer=0, middle=0, inner=0, active=0;
    if (!read_game_value(base+0x0ABC3B18,outer) || !read_game_value(base+0x099A9FE8,middle) ||
        !read_game_value(base+0x0A95DF30,inner)) return 0;
    const auto ecs=checked_function<std::uintptr_t (*)(std::uint32_t)>(base,resolve_shape_entity.rva)(handle);
    const auto branch=component(ecs,outer);
    std::uintptr_t object=0, group=0, store=0;
    if (!branch || !read_game_value(branch+8,object)) return 0;
    const auto record=component(object,middle);
    if (!record || !read_game_value(record+0x18,group) || !group ||
        !read_game_value(group+0xC0+inner,active) || active==0xFF ||
        !read_game_value(group+0x10+8*active,store)) return 0;
    return store;
}
bool read_view(std::uintptr_t store, ControlView& view) {
    view.store = store;
    return store && read_game_value(store+0x68, view.frame) && view.frame &&
        read_game_value(store+0x20, view.list) && view.list &&
        read_game_value(store+0x50, view.count) && view.count && view.count <= 50000;
}

bool sample(Shape& target, const ControlView& view) {
    for (std::uint32_t i=0;i<view.count;++i) {
        const auto record=view.list+12*i;
        std::uint32_t hash=0, type=0;
        std::uint16_t slot=0;
        if (!read_game_value(record+4,type)) return false;
        if (type!=0x2DEEFADD) continue;
        if (!read_game_value(record,hash) || !read_game_value(record+10,slot)) return false;
        for (std::size_t a=0;a<axis_count;++a) {
            if (hash != axes[a].more && (axes[a].less == 0 || hash != axes[a].less)) continue;
            float value=0;
            if (!read_game_value(view.frame+4*slot,value) || !valid_control_value(value)) return false;
            const auto index=2*a+(hash==axes[a].less);
            auto& knob = target.axes[index];
            if (knob.id && knob.slot != slot) return false;
            knob = {hash, slot, value, value};
            break;
        }
    }
    return true;
}

bool shape_supported(const Shape& shape) {
    unsigned channels = 0;
    bool fat = false, muscle = false;
    for (std::size_t i=0; i<axis_count; ++i) {
        if (axes[i].muscle && shape.axes[2*i].id) {
            muscle = true;
            ++channels;
        } else if (complete_pair(shape.axes[2*i], shape.axes[2*i+1])) {
            fat = true;
            channels += 2;
        }
    }
    return fat && muscle && channels >= 4;
}

void write(std::uintptr_t base, std::uintptr_t store, std::uint32_t id, float value) {
    checked_function<void (*)(std::uintptr_t,std::uint32_t,float)>(base,set_control.rva)(store,id,value);
}

bool read_knob(const ControlView& view, const Knob& knob, float& value) {
    ControlView current{};
    return read_view(view.store, current) && view.same_snapshot(current) &&
        read_game_value(current.frame+4*knob.slot, value) && valid_control_value(value);
}

bool set_knob(std::uintptr_t base, const ControlView& view, Knob& knob, float value) {
    float actual=0;
    if (!read_knob(view, knob, actual)) return false;
    if (value == 0.f ? actual == 0.f : close(actual, value)) return true;
    knob.attempt(actual, value);
    write(base, view.store, knob.id, value);
    if (!read_knob(view, knob, actual) || !(value == 0.f ? actual == 0.f : close(actual, value))) return false;
    knob.prior_written = false;
    return true;
}

bool rebind(const ControlView& view, const ToggleTarget& owner, std::uint64_t model, bool require_shape) {
    Shape replacement{};
    ControlView current{};
    // 过渡表缺少已写槽或读不到值时仍保留原值记录，等完整的新表再处理。
    if (!sample(replacement, view) || !read_view(view.store, current) || !view.same_snapshot(current) ||
        !includes_owned_channels(replacement, state) || (require_shape && !shape_supported(replacement))) return false;
    // 新外观复制了菜单写入值时沿用真正原值，不把写过的槽当作新的基线。
    if (inherited_profile(replacement, state)) {
        for (std::size_t i=0; i<axis_count*2; ++i) {
            auto& knob = replacement.axes[i];
            if (knob.id) knob = sampled_knob(knob.id, knob.slot, knob.baseline, state.axes[i]);
        }
    }
    replacement.owner = owner;
    replacement.model = model;
    replacement.store = view.store;
    replacement.slots = view.list;
    replacement.count = view.count;
    state = replacement;
    return true;
}

V34Status restore(std::uintptr_t base) {
    if (!state.owner.entity) return applied_v34;
    const int id=scene_v22::compare_identity(base,state.owner,false);
    if (id==-2) {
        state={};
        return applied_v34;
    }
    if (id!=0) return unconfirmed_v34;
    const auto model=ped_model(state.owner.entity);
    if (!model) return unconfirmed_v34;
    if (model!=state.model) {
        state={};
        return applied_v34;
    }
    ControlView view{};
    if (!read_view(control_store(base,state.owner.handle), view)) return unconfirmed_v34;
    if (!view.same_layout(state) &&
        !rebind(view, state.owner, state.model, false)) return unconfirmed_v34;
    bool pending=false;
    for (auto& knob:state.axes) {
        if (!knob.written) continue;
        float actual=0;
        if (!read_knob(view, knob, actual)) return unconfirmed_v34;
        if (knob.owns(actual)) {
            write(base, view.store, knob.id, knob.baseline);
            if (!read_knob(view, knob, actual)) return unconfirmed_v34;
            if (!close(actual, knob.baseline)) {
                pending=true;
                continue;
            }
        }
        knob.written=knob.prior_written=false;
    }
    if (pending) return unconfirmed_v34;
    state={};
    return applied_v34;
}
V34Status tick(std::uintptr_t base, unsigned request, ULONGLONG now) {
    if (state.faulted) return unconfirmed_v34;
    const auto owner=request ? scene_v22::controlled(base) : ToggleTarget{};
    const auto model=ped_model(owner.entity);
    const auto chosen=preset_for(model, request);
    if (!chosen || !state.owner.same(owner) || state.model!=model) {
        const auto status=restore(base);
        if (status!=applied_v34) return status;
    }
    if (!chosen) return request ? not_ready_v34 : applied_v34;
    if (chosen>=sizeof(shape_presets)/sizeof(shape_presets[0])) return unavailable_v34;
    if (state.owner.entity && state.applied==chosen && !(request & 64u)) return applied_v34;
    if (state.attempted==chosen && now<state.next)
        return state.applied==chosen ? applied_v34 : unconfirmed_v34;

    ControlView view{};
    if (!read_view(control_store(base,owner.handle), view)) return not_ready_v34;
    if ((!state.owner.entity || !view.same_layout(state)) &&
        !rebind(view, owner, model, true)) return state.owner.entity ? unconfirmed_v34 : not_ready_v34;
    state.next=now+250;
    state.attempted=chosen;
    const auto preset = shape_presets[chosen];
    const auto apply = [&](Knob& knob, float value) { return set_knob(base, view, knob, value); };
    bool pending=false;
    for (std::size_t axis=0;axis<axis_count;++axis) {
        auto& more = state.axes[2*axis];
        auto& less = state.axes[2*axis+1];
        if (axes[axis].muscle) {
            if (more.id && !apply(more, preset.muscle)) pending=true;
        } else if (!apply_fat(preset.fat, more, less, apply)) pending=true;
    }
    state.applied=pending?0:chosen;
    return pending?unconfirmed_v34:applied_v34;
}
bool available(std::uintptr_t base) { return supported(base,{resolve_shape_entity,set_control}); }
V34Status frame(std::uintptr_t base,unsigned request,ULONGLONG now) {
    __try { return with_ammo_lock(base,[&]{ return tick(base,request,now); }); }
    __except (EXCEPTION_EXECUTE_HANDLER) {
        const bool had=state.owner.entity;
        if (state.faulted || !request || !ammo_lock_usable()) state.faulted=true;
        script.capabilities&=~mask(physique);
        return had?unconfirmed_v34:unavailable_v34;
    }
}
}  // namespace shape_v22

extern "C" int mandy_v24_physique_test() noexcept {
    using namespace shape_v22;
    if (preset_for(protagonists[0], 1u | (4u << 3) | 64u) != 1u ||
        preset_for(protagonists[1], 1u | (4u << 3) | 64u) != 4u ||
        preset_for(42, 1u | (4u << 3) | 64u) != 0u ||
        shape_presets[1].fat >= 0.f || shape_presets[1].muscle != 1.f ||
        shape_presets[2].fat != 0.f || shape_presets[2].muscle <= shape_presets[3].muscle ||
        shape_presets[3].fat <= 0.f || shape_presets[4].fat >= shape_presets[1].fat || shape_presets[4].muscle != 0.f)
        return __LINE__;

    Knob more{axes[0].more,0,.90f}, less{axes[0].less,1};
    float live[]{more.baseline, less.baseline};
    const auto apply = [&](const Knob& knob, float value) {
        live[knob.slot] = value;
        return !(live[0] > 0.f && live[1] > 0.f);
    };
    if (!apply_fat(shape_presets[4].fat, more, less, apply) || live[0] != 0.f || live[1] != -shape_presets[4].fat ||
        !apply_fat(shape_presets[3].fat, more, less, apply) || live[0] != shape_presets[3].fat || live[1] != 0.f ||
        !apply_fat(shape_presets[2].fat, more, less, apply) || live[0] != 0.f || live[1] != 0.f)
        return __LINE__;
    unsigned touched=0;
    if (apply_fat(shape_presets[1].fat, more, less, [&](const Knob& knob, float) {
            touched += knob.id == more.id ? 1u : 10u;
            return false;
        }) || touched != 1) return __LINE__;
    Knob missing{};
    if (!apply_fat(shape_presets[4].fat, more, missing, [&](const Knob&, float) {
            ++touched;
            return false;
        }) || touched != 1) return __LINE__;

    more.attempt(.90f, 0.f);
    more.attempt(0.f, .80f);
    if (!more.owns(0.f) || !more.owns(.80f) || more.owns(.10f)) return __LINE__;
    const auto inherited = sampled_knob(more.id, 7, .80f, more);
    const auto fresh = sampled_knob(more.id, 7, .10f, more);
    if (!inherited.written || inherited.slot != 7 || inherited.baseline != .90f ||
        fresh.written || fresh.baseline != .10f) return __LINE__;

    Shape prior{}, copy{};
    less.attempt(0.f, .65f);
    prior.axes[0] = more;
    prior.axes[1] = less;
    copy.axes[0] = {more.id, 5, 0.f};
    if (inherited_profile(copy, prior) || includes_owned_channels(copy, prior)) return __LINE__;
    copy.axes[1] = {less.id, 6, .65f};
    if (!inherited_profile(copy, prior) || !includes_owned_channels(copy, prior)) return __LINE__;
    copy.axes[0].baseline = .21f;
    if (inherited_profile(copy, prior)) return __LINE__;
    if (!valid_control_value(0.f) || valid_control_value(1.51f) || valid_control_value(-.51f)) return __LINE__;
    const ControlView view{3, 5, 7, 9};
    if (!view.same_snapshot({3, 5, 7, 9}) || view.same_snapshot({3, 5, 1, 9}) ||
        view.same_snapshot({3, 5, 7, 1})) return __LINE__;
    return 0;
}
