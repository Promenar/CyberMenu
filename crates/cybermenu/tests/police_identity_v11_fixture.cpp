#include "../src/gameplay_police_identity_v11.hpp"
#include <cstdio>

namespace {
using namespace police_identity_v11;

constexpr Ped protagonist{101, 17, 88, 4, 123};
constexpr Ped alternate{102, 18, 91, 4, 987};
constexpr Ped reused{101, 17 + (1 << 22), 99, 4, 123};
constexpr Group saved{51, 61, 61, 71, 3, 3, 13, 23};
constexpr Group cop{51, 61, 62, police_group, 4, 4, 13, 24};
constexpr Group other{51, 61, 63, 72, 7, 7, 13, 25};

struct Game {
    Ped controller = protagonist;
    Group state = saved;
    Ped written{};
    std::uint64_t clock{};
    unsigned writes{};
    bool readable = true, retired{}, apply = true, revert = true, lose_read_after_apply{}, default_changed_on_apply{};
    bool partial_cache_only{}, membership_lost{};

    Ped current() const { return controller; }
    std::uint64_t now() const { return clock; }
    bool replaced(Ped who) const { return who == protagonist && retired; }
    bool read(Ped who, Group& out, bool permit_stale_cache = false) const {
        if (!readable || retired || who != protagonist || membership_lost ||
            (!permit_stale_cache && !state.cache_matches())) return false;
        out = state;
        return true;
    }
    bool police_for(const Group& from, Group& out) const {
        out = cop;
        out.inherited = from.inherited;
        out.default_member = from.default_member;
        return true;
    }
    bool write(Ped who, const Group& before, const Group& after, bool enabling) {
        if (who != protagonist || !readable || retired || !state.same(before) || !after.same_default(before) ||
            (enabling && controller != who)) return false;
        ++writes;
        written = who;
        if (enabling && partial_cache_only) {
            state.cached_index = after.index;
            return true;
        }
        if (enabling ? apply : revert) {
            state = after;
            // 使用同组恢复时，原生成员节点可重新分配。
            state.active_member = enabling ? cop.active_member : 99;
        }
        if (enabling && default_changed_on_apply) {
            state.inherited = 75;
            state.default_member = 15;
        }
        if (enabling && lose_read_after_apply) readable = false;
        return true;
    }
};

#define CHECK(expr) do { if (!(expr)) return __LINE__; } while (false)

int exercise() {
    {
        MembershipNode nodes[]{{11, UINT16_MAX, 1}, {12, 0, 2}, {13, 1, UINT16_MAX},
            {14, UINT16_MAX, UINT16_MAX}};
        const auto read = [&](std::uint16_t at, MembershipNode& out) {
            if (at >= 4) return false;
            out = nodes[at];
            return true;
        };
        CHECK(belongs_to_group(0, 1, 12, 4, read));
        CHECK(belongs_to_group(0, 2, 13, 4, read));
        CHECK(!belongs_to_group(3, 1, 12, 4, read));
        CHECK(!belongs_to_group(0, 1, 99, 4, read));
        nodes[0].next = 3;
        CHECK(!belongs_to_group(0, 1, 12, 4, read));
        nodes[0] = {11, 2, 1};
        nodes[2] = {13, 1, 0};
        CHECK(!belongs_to_group(3, 1, 12, 4, read));
    }
    {
        Session session;
        Game game;
        session.step(game, Command::observe);
        CHECK(session.status == Status::off && game.writes == 0);
        session.step(game, Command::toggle);
        CHECK(session.status == Status::active && session.original_evidence == 7 && game.state.same(cop));
        CHECK(game.controller == protagonist && game.written == protagonist && game.writes == 1);
        session.step(game, Command::observe);
        CHECK(session.status == Status::active && game.writes == 1);
        session.step(game, Command::toggle);
        CHECK(session.status == Status::off && game.writes == 2);
        CHECK(game.state.same_active(saved) && game.state.same_default(saved));
        CHECK(game.state.active_member != saved.active_member && game.controller == protagonist);
    }
    {
        Session session;
        Game game;
        game.state.active = 0;
        session.step(game, Command::toggle);
        CHECK(session.status == Status::unavailable && session.diagnostic == Diagnostic::inherited_only);
        CHECK(session.original_evidence == 1 && game.writes == 0);
    }
    {
        Session session;
        Game game;
        game.state = cop;
        session.step(game, Command::toggle);
        CHECK(session.status == Status::unavailable && session.diagnostic == Diagnostic::already_police);
        CHECK(session.original_evidence == 3 && game.writes == 0);
    }
    {
        Session session;
        Game game;
        game.apply = false;
        session.step(game, Command::toggle);
        CHECK(session.status == Status::unavailable && session.diagnostic == Diagnostic::write_unconfirmed);
        CHECK(game.writes == 1 && game.state.same(saved));
    }
    {
        Session session;
        Game game;
        game.partial_cache_only = true;
        session.step(game, Command::toggle);
        CHECK(session.status == Status::unavailable && session.diagnostic == Diagnostic::write_unconfirmed);
        CHECK(game.state.same_active(saved) && game.state.same_default(saved) && game.state.cache_matches());
        CHECK(game.writes == 2 && game.written == protagonist);
    }
    {
        Session session;
        Game game;
        session.step(game, Command::toggle);
        game.state.cached_index = other.index;
        session.step(game, Command::restore);
        CHECK(session.status == Status::superseded && game.writes == 1 && game.state.cached_index == other.index);
    }
    {
        Session session;
        Game game;
        session.step(game, Command::toggle);
        game.membership_lost = true;
        session.step(game, Command::restore);
        CHECK(session.status == Status::restore_retry && session.original_ped == protagonist && game.writes == 1);
        game.membership_lost = false;
        session.step(game, Command::observe);
        CHECK(session.status == Status::restore_retry && game.writes == 1);
        session.step(game, Command::toggle);
        CHECK(session.status == Status::off && game.writes == 2);
    }
    {
        Session session;
        Game game;
        game.lose_read_after_apply = true;
        session.step(game, Command::toggle);
        CHECK(session.status == Status::restore_retry && game.writes == 1 && game.state.same(cop));
        game.readable = true;
        session.step(game, Command::restore);
        CHECK(session.status == Status::unavailable && game.state.same_active(saved) && game.writes == 2);
    }
    {
        Session session;
        Game game;
        game.default_changed_on_apply = true;
        session.step(game, Command::toggle);
        CHECK(session.status == Status::unavailable && game.state.same_active(saved) && game.writes == 2);
        CHECK(game.state.inherited == 75 && game.state.default_member == 15);
    }
    {
        Session session;
        Game game;
        session.step(game, Command::toggle);
        game.state.inherited = 75;
        game.state.default_member = 15;
        session.step(game, Command::toggle);
        CHECK(session.status == Status::off && game.state.same_active(saved) && game.writes == 2);
        CHECK(game.state.inherited == 75 && game.state.default_member == 15);
    }
    {
        Session session;
        Game game;
        session.step(game, Command::toggle);
        game.state = other;
        session.step(game, Command::toggle);
        CHECK(session.status == Status::superseded && game.state.same(other) && game.writes == 1);
    }
    {
        Session session;
        Game game;
        session.step(game, Command::toggle);
        game.state.active_member = 73;
        session.step(game, Command::observe);
        CHECK(session.status == Status::superseded && game.state.active_member == 73 && game.writes == 1);
    }
    {
        Session session;
        Game game;
        session.step(game, Command::toggle);
        game.controller = alternate;
        session.step(game, Command::observe);
        CHECK(session.status == Status::off && game.state.same_active(saved) && game.writes == 2);
        CHECK(game.written == protagonist && game.controller == alternate);
    }
    {
        Session session;
        Game game;
        session.step(game, Command::toggle);
        game.controller = reused;
        game.retired = true;
        session.step(game, Command::observe);
        CHECK(session.status == Status::superseded && game.writes == 1 && game.controller == reused);
    }
    {
        Session session;
        Game game;
        session.step(game, Command::toggle);
        session.fault();
        CHECK(session.status == Status::restore_retry && session.original_ped == protagonist);
        session.step(game, Command::observe);
        CHECK(session.status == Status::restore_retry && game.writes == 1);
        session.step(game, Command::toggle);
        CHECK(session.status == Status::off && game.state.same_active(saved) && game.writes == 2);
    }
    {
        Session session;
        Game game;
        session.step(game, Command::toggle);
        game.revert = false;
        session.step(game, Command::toggle);
        for (int i = 0; i < 4; ++i) {
            game.clock += 750;
            session.step(game, Command::observe);
        }
        CHECK(session.status == Status::restore_retry && game.writes == 4);
        game.revert = true;
        session.step(game, Command::toggle);
        CHECK(session.status == Status::off && game.writes == 5);
    }
    return 0;
}
}

int main() {
    if (const auto line = exercise()) {
        std::fprintf(stderr, "police identity fixture failed at line %d\n", line);
        return 1;
    }
    std::puts("police identity fixture passed");
}
