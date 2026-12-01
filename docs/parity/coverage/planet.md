# Planet

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| emblem board: five button rects (HARD/NORMAL/EASY/FREE/DRUM) in `State_Planet.bnd` rects 1..5, hit-tested by `planet_hit` | `docs/parity/planet.md` (bnd walk) | `PLANET_*_RECT` (side.rs) | `pinned` | shell constants + `static_planet_emblem_tests` |
| emblem pick cues ui effect slot 1 and enters Channel | `mod.rs` `planet_emblem_pick_cues_effect_one` | PlanetAction::Emblem | `ported` | shell test |

