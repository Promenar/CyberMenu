// MetaPed 键格式与换装函数参考 Kerosene（MIT）的 metaped.cpp 和 looks.cpp。
// https://github.com/ACDevkit/Kerosene/tree/a4721fd9c3dfb6765d0f4fc1e4c337f1d3a93914/src
namespace wardrobe_v22 {
constexpr GameEntry meta_ped{0x00FE83B0,0xDDD56AFA9F62B83Cull};
constexpr GameEntry make_ref{0x002A6520,0x9E115E360E4B4541ull};
constexpr GameEntry resident{0x019E4DD0,0x522C0D62AEF4188Dull};
constexpr GameEntry request{0x007A0E80,0xBE7C1230F7FD79F7ull};
constexpr GameEntry item_key{0x01A67930,0x75E3C6276C040F39ull};
constexpr GameEntry equip_piece{0x03E82A30,0x4BD8E306FB650F78ull};
constexpr GameEntry equip_piece_core{0x03EB8F90,0x287C1253041F6313ull};
constexpr GameEntry unequip_item{0x03E8F1D0,0xF914D577F2B622D2ull};
constexpr GameEntry model_record{0x000BF810,0xF86D1E0A6FC360D1ull};
constexpr GameEntry look_key{0x05B56080,0xD8E40747B6FC1845ull};
constexpr GameEntry look_record{0x02778940,0xA7C7F357A6E8D52Bull};
constexpr GameEntry equip_look{0x019E4E60,0x8CBFF108E8EB2003ull};

struct alignas(16) Key { std::uint64_t lo{}; std::uint32_t hi{}, pad{}; };
struct Piece { std::uint64_t lo; std::uint32_t hi, category, item, pad; };
struct Target { std::uint32_t handle, pad; std::uint64_t model; };
static_assert(sizeof(Piece)==24 && sizeof(Target)==16);
constexpr unsigned max_pieces=160;
std::atomic<bool> loaded{false}, fault{false};
ULONGLONG next_accessory{};

bool available(std::uintptr_t base) {
    return supported(base,{meta_ped,make_ref,resident,request,item_key,equip_piece,equip_piece_core,unequip_item,
                           model_record,look_key,look_record,equip_look,entity_from_ref});
}
std::uintptr_t entity(std::uintptr_t base, Target target) {
    if (!target.model) return 0;
    const auto ped=valid_ped(base,target.handle);
    return ped && shape_v22::ped_model(ped)==target.model?ped:0;
}
GameRef ref_of(std::uintptr_t base,std::uintptr_t ped) {
    alignas(16) GameRef ref{};
    if (ped) checked_function<void (*)(std::uintptr_t,GameRef*,int)>(base,make_ref.rva)(ped,&ref,2);
    return resolve_entity_ref(base,ref)==ped?ref:GameRef{};
}
int gender(std::uintptr_t ped) {
    std::uintptr_t model=0;
    std::uint32_t value=0;
    if (!ped || !read_game_value(ped+0x20,model) || !model || !read_game_value(model+0x264,value)) return -1;
    return value!=0 && value!=0xF6A70676u;
}
int capture(std::uintptr_t base,Target target,Piece* out,std::uint32_t capacity) {
    const auto ped=entity(base,target);
    if (!ped) return -1;
    const auto meta=checked_function<std::uintptr_t (*)(std::uint32_t)>(base,meta_ped.rva)(target.handle);
    std::uint32_t count=0;
    if (!meta || !read_game_value(meta+0x160,count) || !count || count>capacity || count>max_pieces) return -1;
    for (unsigned i=0;i<count;++i) {
        std::uintptr_t block=0, definition=0, record=0;
        if (!read_game_value(meta+0x168+8*(i/3),block) || !block) return -1;
        const auto at=block+(i%3)*0x28;
        if (!read_game_value(at,definition) || !definition || !read_game_value(at+8,record)) return -1;
        auto& part=out[i];
        part={};
        if (!read_game_value(definition+0x50,part.item) || !read_game_value(definition+0x54,part.category)) return -1;
        if (!record || !part.item) continue;
        for (unsigned off=0;off<=0x20;off+=4) {
            std::uint64_t lo=0;
            std::uint32_t hi=0;
            if (!read_game_value(record+off,lo) || !read_game_value(record+off+8,hi)) break;
            if (std::uint32_t(lo)!=part.item || (hi>>24)!=0xFF) continue;
            part.lo=lo;
            part.hi=hi;
            break;
        }
    }
    return entity(base,target)==ped?static_cast<int>(count):-1;
}
bool ask_asset(std::uintptr_t base, const Key& key) {
    alignas(16) Key receipt{};
    alignas(16) float origin[4]{};
    alignas(16) std::uint64_t delegates[8]{};
    checked_function<void (*)(Key*,const Key*,std::uint32_t,const float*,const void*,const void*)>(
        base,request.rva)(&receipt,&key,0,origin,delegates,delegates+4);
    return receipt.lo==key.lo && receipt.hi==key.hi;
}
int resolved_asset(std::uintptr_t base,const Key& key) {
    if (!key.lo || key.hi>>24!=0xFF) return -1;
    if (checked_function<bool (*)(const Key*)>(base,resident.rva)(&key)) return 1;
    return ask_asset(base,key)?0:-1;
}
bool matches_controlled(std::uintptr_t base,Target target,std::uintptr_t ped) {
    const auto actor=scene_v22::controlled(base);
    return ped && actor.entity==ped && actor.handle==target.handle;
}
int put_piece(std::uintptr_t base,Target target,const Piece& piece,bool current_only=false) {
    const auto ped=entity(base,target);
    if (!ped || !piece.item || std::uint32_t(piece.lo)!=piece.item ||
        piece.hi>>24!=0xFF || (piece.hi&0xf)!=1 || gender(ped)!=int((piece.hi&0xff)>>4)) return -1;
    const Key key{piece.lo,(piece.hi&0xFF00FFFFu)|0x000F0000u,0};
    const auto ready=resolved_asset(base,key);
    if (ready!=1) return ready;
    const auto ref=ref_of(base,ped);
    if (ref.empty() || entity(base,target)!=ped || (current_only && !matches_controlled(base,target,ped))) return -1;
    return guarded_ammo_vm<std::uint8_t>(base,equip_piece,ref.a,ref.b,key.lo,key.hi,1u)?1:0;
}
bool remove(std::uintptr_t base,Target target,Piece worn) {
    const auto ped=entity(base,target);
    const auto ref=ref_of(base,ped);
    if (ref.empty() || !worn.item || !worn.lo || entity(base,target)!=ped) return false;
    guarded_ammo_vm(base,unequip_item,ref.a,ref.b,worn.item);
    return true;
}
// 由游戏根据目标穿戴类型生成部件键，保持包号和部件编号。
bool build_piece(std::uintptr_t base,Target target,std::uint32_t item,std::uint32_t pack,Piece& out) {
    const auto ped=entity(base,target);
    const auto sex=gender(ped);
    if (sex<0 || !item) return false;
    Key key{};
    checked_function<void (*)(Key*,std::uint32_t,std::uint32_t,std::uint32_t)>(base,item_key.rva)(&key,item,sex,pack);
    if (std::uint32_t(key.lo)!=item || key.hi>>24!=0xFF) return false;
    key.hi=(key.hi & 0xFF00FFFFu)|0x000F0000u;
    out={key.lo,key.hi,0,item,0};
    return true;
}
bool model_look_for(std::uintptr_t base,std::uint64_t hash,unsigned index,Key& out,std::uintptr_t expected=0) {
    std::uint32_t filed=0,number=0x3FFFFFu;
    if (!hash || index>=64) return false;
    const auto model=checked_function<std::uintptr_t (*)(std::uint64_t,std::uint32_t*,std::uint8_t)>(
        base,model_record.rva)(hash,&number,1);
    if (!model || (expected && model!=expected) || !read_game_value(model+0x21C,filed) || !filed ||
        (number & 0x3FFFFFu)==0x3FFFFFu) return false;
    checked_function<void (*)(Key*,std::uint32_t,unsigned)>(base,look_key.rva)(&out,number & 0x3FFFFFu,index);
    return out.lo && std::uint32_t(out.lo>>32)==filed && out.hi>>24==0xFF && (out.hi&0xF)==4;
}
bool model_look(std::uintptr_t base,Target target,unsigned index,Key& out) {
    const auto ped=entity(base,target);
    std::uintptr_t model=0;
    return ped && read_game_value(ped+0x20,model) && model && model_look_for(base,target.model,index,out,model);
}
constexpr bool same_stock_flags(std::uint32_t left,std::uint32_t right) {
    // 同版的目录键和实体键在此资源标志位可不同，其余位仍须相等。
    return ((left^right)&~0x00020000u)==0;
}
static_assert(same_stock_flags(0xFF030404u,0xFF010404u) &&
              !same_stock_flags(0xFF030404u,0xFF010414u) &&
              !same_stock_flags(0xFF030404u,0xFF010401u));
bool stock_bank(std::uintptr_t base,std::uint64_t model,unsigned index,const Key& wanted) {
    // 生成器、完成回调的捕获复制、请求号发布及派发必须属于同一版。
    if (!supported(base,{
        {0x0087F790,0xDE4045D1E6599DCBull}, {0x00C4FF40,0xF081B30E55D2922Dull},
        {0x00C4FFDA,0x10E94A6A76D4E4B4ull}, {0x00C501C5,0xA8BF417A13B88F02ull},
        {0x00C50C0D,0x98EF011259630248ull}, {0x00C510C3,0x5142C2196F089382ull},
        {0x011994C1,0x07D80065ECBBC0A9ull}, {0x001167B0,0xA915B37B3C9C7D11ull},
        {0x00004380,0xF5080FB3D208BB80ull}})) return false;
    Key found{};
    return model_look_for(base,model,index,found) && found.lo==wanted.lo && same_stock_flags(found.hi,wanted.hi);
}
int stock_probe(std::uintptr_t base,Target target,const Key& look,const Key& hat) {
    const auto ped=entity(base,target);
    if (!ped) return -1;
    const auto meta=checked_function<std::uintptr_t (*)(std::uint32_t)>(base,meta_ped.rva)(target.handle);
    std::uintptr_t list=0;
    std::uint32_t count=0;
    if (!meta || !read_game_value(meta+0x154,count) || !count || count>64 ||
        !read_game_value(meta+0x158,list) || !list) return -1;
    bool found_hat=false;
    for (unsigned i=0;i<count;++i) {
        std::uintptr_t definition=0;
        Key actual{};
        if (!read_game_value(list+8*i,definition) || !definition ||
            !read_game_value(definition+0x3E0,actual.lo) ||
            !read_game_value(definition+0x3E8,actual.hi)) return -1;
        const auto type=actual.hi&0xFu;
        if (i==0 && (actual.lo!=look.lo || !same_stock_flags(actual.hi,look.hi))) return 0;
        if (i && (type==3 || type==4)) return 0;
        if (type==1 && actual.lo==hat.lo && ((actual.hi^hat.hi)&0xFF00FFFFu)==0) found_hat=true;
    }
    if (!read_game_value(meta+0x160,count) || !count || count>max_pieces) return -1;
    bool worn_hat=false;
    for (unsigned i=0;i<count;++i) {
        std::uintptr_t block=0,definition=0;
        if (!read_game_value(meta+0x168+8*(i/3),block) || !block ||
            !read_game_value(block+(i%3)*0x28,definition)) return -1;
        if (!definition) continue;
        std::uint32_t item=0,category=0;
        if (!read_game_value(definition+0x50,item) || !read_game_value(definition+0x54,category)) return -1;
        if (item==std::uint32_t(hat.lo) && category==0x9925C067u) worn_hat=true;
    }
    if (entity(base,target)!=ped) return -1;
    // 资源键和实际穿戴同步完成后才成功。两者分歧时等待游戏更新。
    if (found_hat!=worn_hat) return 0;
    return found_hat?2:1;
}
int apply_look(std::uintptr_t base,Target target,unsigned index,std::uint64_t expected) {
    Key key{};
    if (!model_look(base,target,index,key) || key.lo!=expected) return -1;
    const auto ready=resolved_asset(base,key);
    if (ready!=1) return ready;
    const auto record=checked_function<std::uintptr_t (*)(const Key*)>(base,look_record.rva)(&key);
    std::uint64_t stamp=0;
    if (!record || !read_game_value(record+0x3D8,stamp)) return 0;
    const auto ped=entity(base,target);
    if (!matches_controlled(base,target,ped)) return -1;
    alignas(16) std::uint64_t delegates[8]{};
    return checked_function<bool (*)(std::uintptr_t,const Key*,std::uint8_t,std::uint64_t,const void*,const void*)>(
        base,equip_look.rva)(ped,&key,2,stamp,delegates,delegates+4)?1:0;
}

constexpr unsigned accessory_slot(std::uint32_t cat) {
    switch(cat){
    case 0x9925C067: case 0x1D79B81C: case 0xF9C3EB12: return 1; // 帽子
    case 0xD49A5421: case 0xBE054C73: case 0x1C1DD8CE:
    case 0x7A4CDFC3: case 0xBD36AE49: case 0x3599A872: return 2; // 眼镜和护目镜
    case 0x119F1244: case 0xFC12C26E: case 0x6AA98185: return 4; // 头盔可更换
    default:return 0;
    }
}
struct AccessoryState {
    ToggleTarget owner{};
    std::uint64_t model{};
    Piece pieces[2]{};
    ULONGLONG retry[2]{};
    bool requested[2]{};
} acc{};

V34Status accessory_frame(std::uintptr_t base,unsigned modes,ULONGLONG now) {
    using namespace scene_v22;
    const auto target=modes ? controlled(base) : ToggleTarget{};
    const auto model=shape_v22::ped_model(target.entity);
    const auto read=[&](const ToggleTarget& actor){return primary_flag(base,actor,can_drop_props);};
    const auto write=[&](const ToggleTarget& actor,int value){return set_primary_flag(base,actor,can_drop_props,value);};
    if ((!target.entity || !no_drops.target.same(target) || modes!=3) && !release(no_drops,now,read,write)) return unconfirmed_v34;
    if (!target.entity || !acc.owner.same(target) || acc.model!=model) acc={target,model};
    if (!modes) return applied_v34;
    if (!target.entity || !model) return not_ready_v34;
    if (modes==3 && !hold(no_drops,target,0,read,write)) return unconfirmed_v34;
    if (now<next_accessory) return applied_v34;
    next_accessory=now+200;
    Piece current[max_pieces]{};
    const Target actor{target.handle,0,model};
    const auto total=capture(base,actor,current,max_pieces);
    if (total<0) return not_ready_v34;
    V34Status status=applied_v34;
    for(unsigned i=0;i<2;++i){
        const unsigned bit=1u<<i;
        if (!(modes & bit)) {
            acc.requested[i]=false;
            acc.pieces[i]={};
            continue;
        }
        bool helmed=false;
        Piece worn{};
        for(int index=0;index<total;++index){
            const auto slot=accessory_slot(current[index].category);
            if (slot==4) helmed=true;
            if (slot==bit && (!worn.item || (!worn.lo && current[index].lo))) worn=current[index];
        }
        if (worn.item) {
            acc.pieces[i]=worn;
            acc.retry[i]=0;
        } else if (acc.requested[i] && acc.pieces[i].lo && !(i==0 && helmed) && now>=acc.retry[i]) {
            acc.retry[i]=now+650;
            if (put_piece(base,actor,acc.pieces[i],true)<0) status=unconfirmed_v34;
        } else if (modes!=3 && worn.item==0 && acc.pieces[i].item==0) status=not_ready_v34;
        acc.requested[i]=true;
    }
    return status;
}

bool safe(std::uintptr_t base) {
    return script.base==base && loaded && !fault && ammo_lock_usable() &&
        ammo_thread_id()!=UINT32_MAX && game_foreground();
}
template<class Fn>
int call(std::uintptr_t base,const Fn& f) {
    if (!safe(base)) return -1;
    __try { return with_ammo_lock(base,[&]{return f();}); }
    __except (EXCEPTION_EXECUTE_HANDLER) {
        fault=true;
        return -1;
    }
}
}  // namespace wardrobe_v22
