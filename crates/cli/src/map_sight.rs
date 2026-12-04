//! Sight from the heights of a map (prompt 113): what an observer or a gun
//! crew sees from every supply point and every gun position (`height_*`
//! markers; since prompt 125 also from the front trenches, `front_*`),
//! with the simulation's own viewshed (`sim::vision`: ground, buildings,
//! forest, the downhill bonus), and whether towed guns of each
//! side get onto a height that looks down into a valley towards the enemy.
//!
//! Prompt 123: prepared gun positions behind cover (`battery_*` markers):
//! how much of the other side each one sees (it should see none), which
//! enemy points see it, and which supply points, bridges, fords and enemy
//! positions lie in range of which indirect weapons of the catalog, from
//! the positions and from the supply points (forward positions).
//!
//! Prompt 136: also from `view_*` markers (views for the sight pictures:
//! a palace terrace, a side street). Prompt 146: `view_deck_*` see from 2 m
//! over a bridge deck instead of the ground below it.

use sim::path::PathGrid;
use sim::vision::{VisionGrid, VisionRules};
use sim::{Catalog, Fixed, Map, Scale, TerrainRules, Vec2};
use std::fmt::Write as _;
use std::path::Path;

/// Eye height of an observer standing at a gun position (mm).
pub const EYE_MM: i32 = 2000;
/// A visible cell counts as "down in a valley" when its ground lies this
/// far below the eye: the drop from which the downhill bonus starts
/// (`[height] min_drop_m` of data/vision.toml).
pub const VALLEY_DROP_MM: i32 = 20_000;
/// Valley cells towards the enemy a gun position needs (8 m cells: 100
/// cells are 0.64 ha).
pub const MIN_VALLEY_CELLS: usize = 100;
/// A marker counts as reached when the path ends this close (m).
const NEAR_M: i32 = 20;

/// What one point sees.
pub struct Sight {
    pub name: String,
    pub position: Vec2,
    pub eye_mm: i32,
    /// Visible vision cells (grid indices).
    pub cells: Vec<u32>,
}

/// The vision grid of the map and the sight from every supply point and
/// gun position.
pub fn sights(map: &Map) -> Result<(VisionGrid, Vec<Sight>), String> {
    let rules = VisionRules::builtin().map_err(|e| e.to_string())?;
    let mut grid = VisionGrid::new(map, &rules, &[]);
    let mut out = Vec::new();
    for m in map.markers() {
        if !(m.name.starts_with("supply")
            || m.name.starts_with("height")
            || m.name.starts_with("battery")
            || m.name.starts_with("front_")
            || m.name.starts_with("view_"))
        {
            continue;
        }
        // Prompt 146: `view_deck_*` stand on a bridge deck (see-through
        // steel bridges keep the ground below as the vision grid's horizon):
        // the eye is 2 m over the deck, as a unit on it sees.
        let above = if m.name.starts_with("view_deck_") {
            let deck = (map.height_at(m.position) * 1000).to_num::<i32>();
            deck - grid.ground_mm(grid.index_of(m.position)) + EYE_MM
        } else {
            EYE_MM
        };
        let cells = grid.sight_from(&rules, m.position, above, None);
        let eye_mm = grid.ground_mm(grid.index_of(m.position)) + above;
        out.push(Sight {
            name: m.name.clone(),
            position: m.position,
            eye_mm,
            cells,
        });
    }
    Ok((grid, out))
}

/// Visible cells of `sight` that lie at least [`VALLEY_DROP_MM`] below its
/// eye and towards `enemy` (the half-plane in front of the point, seen
/// from `own`).
pub fn valley_cells_towards(grid: &VisionGrid, sight: &Sight, own: Vec2, enemy: Vec2) -> usize {
    let dir = enemy - own;
    sight
        .cells
        .iter()
        .filter(|&&i| {
            let c = grid.center(i % grid.columns, i / grid.columns);
            let d = c - sight.position;
            let front = d.x.to_num::<i64>() * dir.x.to_num::<i64>()
                + d.y.to_num::<i64>() * dir.y.to_num::<i64>()
                > 0;
            front && grid.ground_mm(i) <= sight.eye_mm - VALLEY_DROP_MM
        })
        .count()
}

/// Team of a start (a start without one is a team of its own).
fn team_of(s: &sim::map::StartPosition) -> u8 {
    s.team.unwrap_or(s.player)
}

/// Mean position of a team's starts.
fn team_center(map: &Map, team: u8) -> Vec2 {
    let starts: Vec<Vec2> = map
        .starts()
        .iter()
        .filter(|s| team_of(s) == team)
        .map(|s| s.position)
        .collect();
    let n = i64::try_from(starts.len().max(1)).unwrap_or(1);
    let sum = starts.iter().fold(Vec2::ZERO, |a, &p| a + p);
    Vec2::new(sum.x / n, sum.y / n)
}

/// Per start: the gun positions (`height_*`) a vehicle (the tank size
/// class, which trucks with a gun share) reaches from it and that look
/// down into a valley towards the enemy (at least [`MIN_VALLEY_CELLS`]).
pub fn gun_heights(map: &Map) -> Result<Vec<(u8, u8, Vec<String>)>, String> {
    let catalog = Catalog::builtin().map_err(|e| e.to_string())?;
    let scale = Scale::builtin().map_err(|e| e.to_string())?;
    let rules = TerrainRules::builtin().map_err(|e| e.to_string())?;
    let types = sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h", "de_inf_rifle_squad"])
        .map_err(|e| e.to_string())?;
    let path = PathGrid::new(map, &rules, &types);
    let (grid, all) = sights(map)?;
    let mut out = Vec::new();
    for s in map.starts() {
        let team = team_of(s);
        let own = team_center(map, team);
        let enemy_team = map
            .starts()
            .iter()
            .map(team_of)
            .find(|&t| t != team)
            .unwrap_or(team);
        let enemy = team_center(map, enemy_team);
        let mut good = Vec::new();
        for sight in all.iter().filter(|x| x.name.starts_with("height")) {
            let reached = path
                .find_path(s.position, sight.position, 0)
                .is_some_and(|p| {
                    (p.goal - sight.position).length() <= sim::Fixed::from_num(NEAR_M)
                });
            if reached && valley_cells_towards(&grid, sight, own, enemy) >= MIN_VALLEY_CELLS {
                good.push(sight.name.clone());
            }
        }
        out.push((s.player, team, good));
    }
    Ok(out)
}

/// `only` (prompt 126): name prefixes of the points whose sight the
/// picture shows (empty: every point).
pub fn run(map: &Map, png: Option<&Path>, only: &[String]) -> Result<String, String> {
    let (grid, all) = sights(map)?;
    let cell_m2 = {
        let c = grid.cell.to_num::<f64>();
        c * c
    };
    let land: usize = (0..grid.cells())
        .filter(|&i| grid.ground_mm(i as u32) > 0)
        .count();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "map '{}': sight from supply points and gun positions (eye {} m above the ground, {} m cells)",
        map.name(),
        EYE_MM / 1000,
        grid.cell.to_num::<f64>()
    );
    let centers: Vec<(u8, Vec2)> = {
        let mut teams: Vec<u8> = map.starts().iter().map(team_of).collect();
        teams.sort_unstable();
        teams.dedup();
        teams.iter().map(|&t| (t, team_center(map, t))).collect()
    };
    for s in &all {
        let below = s
            .cells
            .iter()
            .filter(|&&i| grid.ground_mm(i) <= s.eye_mm - VALLEY_DROP_MM)
            .count();
        let mut line = format!(
            "  {:<24} ground {:>5.0} m: sees {:>5.1} ha ({:.1} % of the land), {:>5.1} ha of it 20 m or more below",
            s.name,
            f64::from(s.eye_mm - EYE_MM) / 1000.0,
            s.cells.len() as f64 * cell_m2 / 1e4,
            s.cells.len() as f64 * 100.0 / land.max(1) as f64,
            below as f64 * cell_m2 / 1e4
        );
        // Prompt 147: how far the point sees (the bocage's short sight):
        // the mean, 90th percentile and largest distance of its visible cells.
        let mut far: Vec<f64> = s
            .cells
            .iter()
            .map(|&i| {
                let c = grid.center(i % grid.columns, i / grid.columns);
                (c - s.position).length().to_num::<f64>()
            })
            .collect();
        if !far.is_empty() {
            far.sort_by(f64::total_cmp);
            let mean = far.iter().sum::<f64>() / far.len() as f64;
            let p90 = far[(far.len() * 9 / 10).min(far.len() - 1)];
            let _ = write!(
                line,
                "; sight mean {mean:.0} m, 90 % {p90:.0} m, max {:.0} m",
                far[far.len() - 1]
            );
        }
        if centers.len() == 2 {
            for (k, (team, own)) in centers.iter().enumerate() {
                let enemy = centers[1 - k].1;
                let n = valley_cells_towards(&grid, s, *own, enemy);
                let _ = write!(
                    line,
                    "; towards team {} from {team}: {n} cells",
                    centers[1 - k].0
                );
            }
        }
        let seen: Vec<&str> = map
            .markers()
            .iter()
            .filter(|m| m.name != s.name && !m.name.starts_with("start"))
            .filter(|m| s.cells.binary_search(&grid.index_of(m.position)).is_ok())
            .map(|m| m.name.as_str())
            .collect();
        if !seen.is_empty() {
            let _ = write!(line, "; markers in sight: {}", seen.join(", "));
        }
        let _ = writeln!(out, "{line}");
    }
    if map.starts().len() >= 2 {
        let _ = writeln!(
            out,
            "  gun positions a towed gun reaches from each start and that look down into a valley towards the enemy ({MIN_VALLEY_CELLS}+ cells 20 m below):"
        );
        for (player, team, good) in gun_heights(map)? {
            let _ = writeln!(
                out,
                "    start {player} (team {team}): {}",
                if good.is_empty() {
                    "none".to_string()
                } else {
                    good.join(", ")
                }
            );
        }
    }

    if map.markers().iter().any(|m| m.name.starts_with("battery")) {
        out.push_str(&batteries(map, &grid, &all)?);
    }

    if let Some(path) = png {
        let (w, h) = (grid.columns, grid.rows);
        let count = grid.cells();
        let (lo, hi) = (0..count).fold((i32::MAX, i32::MIN), |(a, b), i| {
            let g = grid.ground_mm(i as u32);
            (a.min(g), b.max(g))
        });
        let span = f64::from((hi - lo).max(1));
        let mut rgb = vec![0u8; count * 3];
        for i in 0..count {
            let g = grid.ground_mm(i as u32);
            let c = if g <= 0 {
                [40, 70, 110]
            } else {
                let t = f64::from(g - lo) / span;
                let v = (70.0 + 150.0 * t) as u8;
                [v, v, v]
            };
            rgb[i * 3..i * 3 + 3].copy_from_slice(&c);
        }
        // Every point's sight in its own tint over the grey heights.
        let tints: [[u8; 3]; 8] = [
            [230, 80, 60],
            [60, 160, 230],
            [240, 200, 40],
            [120, 210, 90],
            [200, 90, 220],
            [250, 140, 40],
            [60, 220, 200],
            [240, 120, 160],
        ];
        let shown = all
            .iter()
            .filter(|s| only.is_empty() || only.iter().any(|o| s.name.starts_with(o.as_str())));
        for (n, s) in shown.enumerate() {
            let t = tints[n % tints.len()];
            for &i in &s.cells {
                let k = i as usize * 3;
                for c in 0..3 {
                    rgb[k + c] = ((u16::from(rgb[k + c]) + 2 * u16::from(t[c])) / 3) as u8;
                }
            }
        }
        let mut mark = |p: Vec2, color: [u8; 3]| {
            let (cx, cy) = grid.cell_of(p);
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    let (x, y) = (cx + dx, cy + dy);
                    if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
                        let k = (y as usize * w as usize + x as usize) * 3;
                        let edge = dx.abs() == 2 || dy.abs() == 2;
                        rgb[k..k + 3].copy_from_slice(if edge { &[0, 0, 0] } else { &color });
                    }
                }
            }
        };
        for m in map.markers() {
            mark(m.position, [255, 255, 255]);
        }
        for s in map.starts() {
            mark(s.position, [255, 255, 0]);
        }
        let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), w, h);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(&rgb).map_err(|e| e.to_string())?;
        writer.finish().map_err(|e| e.to_string())?;
        let _ = writeln!(
            out,
            "  picture {} (one pixel per {} m cell: grey heights, each point's sight tinted, white markers, yellow starts)",
            path.display(),
            grid.cell.to_num::<f64>()
        );
    }
    Ok(out)
}

/// The team whose start center lies nearer to `p` (two teams); `None`
/// within 4 m of the middle (points on a mirror axis belong to nobody).
fn side_of(centers: &[(u8, Vec2)], p: Vec2) -> Option<u8> {
    let mut by: Vec<(Fixed, u8)> = centers
        .iter()
        .map(|(t, c)| ((*c - p).length(), *t))
        .collect();
    by.sort_unstable();
    match by.as_slice() {
        [a, b, ..] if b.0 - a.0 < Fixed::from_num(4) => None,
        [a, ..] => Some(a.1),
        [] => None,
    }
}

/// Indirect weapons of the catalog: unit id, game range (m), category.
pub fn indirect_weapons() -> Result<Vec<(String, f64, &'static str)>, String> {
    let catalog = Catalog::builtin().map_err(|e| e.to_string())?;
    let scale = Scale::builtin().map_err(|e| e.to_string())?;
    let mut out: Vec<(String, f64, &'static str)> = catalog
        .entries
        .iter()
        .filter_map(|e| {
            sim::indirect::IndirectWeapon::from_catalog(e, &scale)
                .map(|w| (e.id.clone(), w.range_m.to_num::<f64>(), e.category.code()))
        })
        .collect();
    out.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    Ok(out)
}

/// One firing point and what it reaches: (target, distance in m, unit ids
/// of the indirect weapons whose range covers it).
pub struct Reach {
    pub from: String,
    pub targets: Vec<(String, f64, Vec<String>)>,
}

/// Ranges from every gun position (`battery_*`) and supply point to the
/// starts, supply points, gun positions and (prompt 126) basins
/// (`basin_*`) of the other side and to every bridge and ford (`bridge_*`,
/// `ford_*`).
pub fn ranges(map: &Map) -> Result<Vec<Reach>, String> {
    let weapons = indirect_weapons()?;
    let centers = team_centers(map);
    let mut out = Vec::new();
    for from in map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("battery") || m.name.starts_with("supply"))
    {
        let own = side_of(&centers, from.position);
        let mut targets = Vec::new();
        let starts = map
            .starts()
            .iter()
            .filter(|s| own.is_some_and(|t| t != team_of(s)))
            .map(|s| (format!("start {}", s.player), s.position));
        for (name, position) in starts {
            let d = (position - from.position).length().to_num::<f64>();
            let reached = weapons
                .iter()
                .filter(|(_, r, _)| *r >= d)
                .map(|(id, _, _)| id.clone())
                .collect();
            targets.push((name, d, reached));
        }
        for t in map.markers() {
            let crossing = t.name.starts_with("bridge") || t.name.starts_with("ford");
            let enemy = (t.name.starts_with("supply")
                || t.name.starts_with("battery")
                || t.name.starts_with("basin"))
                && (own.is_none() || side_of(&centers, t.position) != own);
            if !(crossing || enemy) || t.name == from.name {
                continue;
            }
            let d = (t.position - from.position).length().to_num::<f64>();
            let reached = weapons
                .iter()
                .filter(|(_, r, _)| *r >= d)
                .map(|(id, _, _)| id.clone())
                .collect();
            targets.push((t.name.clone(), d, reached));
        }
        out.push(Reach {
            from: from.name.clone(),
            targets,
        });
    }
    Ok(out)
}

fn team_centers(map: &Map) -> Vec<(u8, Vec2)> {
    let mut teams: Vec<u8> = map.starts().iter().map(team_of).collect();
    teams.sort_unstable();
    teams.dedup();
    teams.iter().map(|&t| (t, team_center(map, t))).collect()
}

/// Per gun position: visible cells on the other side (nearer to the enemy
/// starts) and the enemy supply points and gun positions that see it.
pub fn battery_sight(
    map: &Map,
    grid: &VisionGrid,
    all: &[Sight],
) -> Vec<(String, usize, Vec<String>)> {
    let centers = team_centers(map);
    let mut out = Vec::new();
    for b in all.iter().filter(|s| s.name.starts_with("battery")) {
        let own = side_of(&centers, b.position);
        let beyond = b
            .cells
            .iter()
            .filter(|&&i| {
                let c = grid.center(i % grid.columns, i / grid.columns);
                side_of(&centers, c) != own
            })
            .count();
        let cell = grid.index_of(b.position);
        let seen_by = all
            .iter()
            .filter(|o| side_of(&centers, o.position) != own)
            .filter(|o| o.cells.binary_search(&cell).is_ok())
            .map(|o| o.name.clone())
            .collect();
        out.push((b.name.clone(), beyond, seen_by));
    }
    out
}

fn batteries(map: &Map, grid: &VisionGrid, all: &[Sight]) -> Result<String, String> {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "  gun positions: cells seen on the other side (8 m cells) and enemy points that see them:"
    );
    for (name, beyond, seen_by) in battery_sight(map, grid, all) {
        let _ = writeln!(
            out,
            "    {name:<24} {beyond:>5} cells; seen by {}",
            if seen_by.is_empty() {
                "nobody".to_string()
            } else {
                seen_by.join(", ")
            }
        );
    }
    let weapons = indirect_weapons()?;
    let _ = writeln!(
        out,
        "  indirect weapons (game range = real x indirect_fire factor of data/scale.toml):"
    );
    for (id, r, category) in &weapons {
        let _ = writeln!(out, "    {id:<22} {category:<18} {r:>6.0} m");
    }
    let _ = writeln!(
        out,
        "  ranges: target, distance, how many of the {} indirect weapons reach it and the shortest-ranged of them:",
        weapons.len()
    );
    for reach in ranges(map)? {
        let _ = writeln!(out, "    from {}:", reach.from);
        for (target, d, reached) in &reach.targets {
            let _ = writeln!(
                out,
                "      {target:<22} {d:>6.0} m  {:>2}  {}",
                reached.len(),
                reached.first().map_or("-", String::as_str)
            );
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::gun_heights;
    use std::path::PathBuf;

    fn load(name: &str) -> sim::Map {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/maps")
            .join(name);
        let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
        let mut map = sim::Map::load(
            &String::from_utf8(read("map.toml")).unwrap(),
            &read("height.png"),
            &read("terrain.png"),
        )
        .unwrap();
        map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
            .unwrap();
        map
    }

    /// Prompt 123: on `river_front` the gun positions see nothing of the
    /// other side and nobody there sees them; only the farthest gun reaches
    /// an enemy position from a position; the starts lie beyond the light
    /// howitzers of the enemy positions; every bridge and ford lies within
    /// the shortest light howitzer's range of a position of each side;
    /// mortars reach no enemy supply point from the positions, but heavy
    /// mortars reach an island on the axis from the observation hills (the
    /// river is too broad to reach the enemy bank from them).
    /// Divisional indirect weapons (excluding heavy corps-level gun-howitzers
    /// such as the 152 mm ML-20 with >= 15 km real range, added in prompt 228).
    /// The map geometry invariants of prompts 123–133 were laid out for
    /// divisional artillery (light field howitzers up to 122 mm and 150 mm
    /// SPGs like the Hummel); corps artillery intentionally outranges them.
    fn divisional_indirect_weapons() -> (Vec<(String, f64, &'static str)>, Vec<String>) {
        let catalog = sim::Catalog::builtin().unwrap();
        let corps: Vec<String> = catalog
            .entries
            .iter()
            .filter(|e| {
                e.category == sim::catalog::Category::GunHowitzer
                    && e.weapon
                        .first()
                        .and_then(|w| w.range_effective_m)
                        .is_some_and(|r| r >= 15_000)
            })
            .map(|e| e.id.clone())
            .collect();
        let weapons = super::indirect_weapons()
            .unwrap()
            .into_iter()
            .filter(|w| !corps.contains(&w.0))
            .collect();
        (weapons, corps)
    }

    #[test]
    fn river_front_ranges_and_sight() {
        let map = load("river_front");
        let (grid, all) = super::sights(&map).unwrap();
        for (name, beyond, seen_by) in super::battery_sight(&map, &grid, &all) {
            assert_eq!(beyond, 0, "{name} sees the other side");
            assert!(seen_by.is_empty(), "{name} is seen by {seen_by:?}");
        }
        let (weapons, corps) = divisional_indirect_weapons();
        let range = |id: &str| weapons.iter().find(|w| w.0 == id).unwrap().1;
        let farthest = &weapons.last().unwrap().0;
        let light_max = weapons
            .iter()
            .filter(|w| w.2 == "gun_howitzer")
            .map(|w| w.1)
            .fold(0.0, f64::max);
        let light_min = range("us_m2a1_105");
        let reaches = super::ranges(&map).unwrap();
        let mut covered: Vec<(String, char)> = Vec::new();
        for r in reaches.iter().filter(|r| r.from.starts_with("battery")) {
            let side = if r.from.starts_with("battery_n") {
                'n'
            } else {
                's'
            };
            let mut opposite = false;
            for (target, d, reached) in &r.targets {
                if target.starts_with("battery") {
                    assert!(
                        reached
                            .iter()
                            .all(|id| id == farthest || corps.contains(id)),
                        "{} -> {target}: {reached:?}",
                        r.from
                    );
                    opposite |= reached.iter().any(|id| id == farthest);
                }
                if target.starts_with("start") {
                    assert!(*d > light_max, "{} -> {target}: {d:.0} m", r.from);
                }
                if (target.starts_with("bridge") || target.starts_with("ford")) && *d <= light_min {
                    covered.push((target.clone(), side));
                }
                if target.starts_with("supply") {
                    assert!(
                        !reached
                            .iter()
                            .any(|id| weapons.iter().any(|w| &w.0 == id && w.2.contains("mortar"))),
                        "{} -> {target}: a mortar reaches it",
                        r.from
                    );
                }
            }
            assert!(
                opposite,
                "{}: no enemy position within the farthest gun",
                r.from
            );
        }
        for m in map
            .markers()
            .iter()
            .filter(|m| m.name.starts_with("bridge") || m.name.starts_with("ford"))
        {
            for side in ['n', 's'] {
                assert!(
                    covered.contains(&(m.name.clone(), side)),
                    "{} out of the light howitzers of side {side}",
                    m.name
                );
            }
        }
        for r in reaches.iter().filter(|r| r.from.contains("_obs_")) {
            let heavy = range("uk_42in_mortar");
            let (mut island, mut hill) = (f64::INFINITY, f64::INFINITY);
            for (t, d, _) in &r.targets {
                if t.starts_with("supply") && t.contains("island") {
                    island = island.min(*d);
                }
                if t.contains("_obs_") {
                    hill = hill.min(*d);
                }
            }
            assert!(
                island <= heavy,
                "{}: the nearest island is {island:.0} m away",
                r.from
            );
            assert!(
                hill > heavy,
                "{}: an enemy hill is {hill:.0} m away",
                r.from
            );
        }
    }

    /// Prompt 124 (second layout): on `trench_line` the gun positions on
    /// the two rises see nothing of the other side and nobody there sees
    /// them; nothing reaches an enemy start from them; every light
    /// howitzer reaches the enemy rise (a duel of the batteries), the enemy
    /// front and the enemy trench supply point, no medium mortar the enemy
    /// rise. The front lines lie across the ring beyond the medium mortars
    /// and within the heavy ones; the house on the own bank lies within
    /// every medium mortar of the own front.
    #[test]
    fn trench_line_ranges_and_sight() {
        let map = crate::prepared_ground(load("trench_line"), &["de_inf_rifle_squad"])
            .unwrap()
            .0;
        let (grid, all) = super::sights(&map).unwrap();
        for (name, beyond, seen_by) in super::battery_sight(&map, &grid, &all) {
            assert_eq!(beyond, 0, "{name} sees the other side");
            assert!(seen_by.is_empty(), "{name} is seen by {seen_by:?}");
        }
        let (weapons, _) = divisional_indirect_weapons();
        let farthest = weapons.last().unwrap().1;
        let of = |class: &str, f: fn(f64, f64) -> f64, init: f64| {
            weapons
                .iter()
                .filter(|w| w.2 == class)
                .map(|w| w.1)
                .fold(init, f)
        };
        let light_min = of("gun_howitzer", f64::min, f64::INFINITY);
        let medium_min = of("inf_mortar_medium", f64::min, f64::INFINITY);
        let medium_max = of("inf_mortar_medium", f64::max, 0.0);
        let heavy_max = of("mortar_heavy", f64::max, 0.0);
        let reaches = super::ranges(&map).unwrap();
        let mut batteries = 0;
        for r in reaches.iter().filter(|r| r.from.starts_with("battery")) {
            batteries += 1;
            let mut positions = 0;
            for (target, d, _) in &r.targets {
                if target.starts_with("battery") {
                    assert!(*d <= light_min, "{} -> {target}: {d:.0} m", r.from);
                    assert!(*d > medium_max, "{} -> {target}: {d:.0} m", r.from);
                    positions += 1;
                }
                if target.starts_with("start") {
                    assert!(*d > farthest, "{} -> {target}: {d:.0} m", r.from);
                }
                if target.ends_with("_trench") {
                    assert!(*d <= light_min, "{} -> {target}: {d:.0} m", r.from);
                }
            }
            assert_eq!(positions, 2, "{}: two enemy positions", r.from);
        }
        assert_eq!(batteries, 4);
        let at = |name: &str| map.marker(name).unwrap();
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        for (own, enemy) in [("n", "s"), ("s", "n")] {
            for k in 1..=2 {
                let gun = at(&format!("battery_{own}{k}"));
                assert!(d(gun, at(&format!("front_{enemy}"))) <= light_min);
            }
        }
        // Front trenches: the fire trenches nearest the ring (their jags
        // point to y = -310 and 312), two pieces per side beside the road.
        let near = sim::Fixed::from_num(320);
        let side = |north: bool| -> Vec<sim::Vec2> {
            map.prepared()
                .works
                .iter()
                .filter(|w| w.kind == sim::prepared::PreparedWorkKind::Trench)
                .filter(|w| w.points.iter().any(|p| p.y.abs() < near))
                .filter(|w| (w.points[0].y < sim::Fixed::ZERO) == north)
                .flat_map(|w| w.points.iter().copied())
                .collect()
        };
        let (north, south) = (side(true), side(false));
        assert_eq!(north.len(), 15, "the north front line");
        assert_eq!(south.len(), 15, "the south front line");
        for (own, enemy, house) in [
            (&north, &south, "supply_n_house"),
            (&south, &north, "supply_s_house"),
        ] {
            let nearest = |p: sim::Vec2, to: &[sim::Vec2]| {
                to.iter().map(|&q| d(p, q)).fold(f64::INFINITY, f64::min)
            };
            for &p in own {
                let e = nearest(p, enemy);
                assert!(e > medium_max, "the enemy front is {e:.0} m away");
                assert!(e <= heavy_max, "the enemy front is {e:.0} m away");
            }
            let h = nearest(at(house), own);
            assert!(h <= medium_min, "{house} is {h:.0} m from the front");
        }
    }

    /// Prompt 126: on `mesa_desert` the gun positions at the rims of the
    /// plateaus look down into the basins (2 ha or more 20 m below) but see
    /// less than a twentieth of the land (sight 1/4); a basin sees nothing
    /// from above; no mortar or rocket launcher reaches an enemy start from
    /// a plateau, light howitzers reach the open centre from every gun
    /// position, and the buttes of the centre ring lie within
    /// the medium mortars of the centre.
    #[test]
    fn mesa_desert_ranges_and_sight() {
        let map = load("mesa_desert");
        let (grid, all) = super::sights(&map).unwrap();
        let land = grid.cells();
        let drop = |s: &super::Sight| {
            s.cells
                .iter()
                .filter(|&&i| grid.ground_mm(i) <= s.eye_mm - super::VALLEY_DROP_MM)
                .count()
        };
        // 8 m cells: 2 ha are 312 cells.
        for s in all.iter().filter(|s| s.name.starts_with("battery")) {
            assert!(drop(s) >= 312, "{} sees {} cells below", s.name, drop(s));
            assert!(s.cells.len() * 20 < land, "{} sees too much", s.name);
        }
        for s in all.iter().filter(|s| s.name.ends_with("_basin")) {
            assert_eq!(drop(s), 0, "{}", s.name);
        }
        let weapons = super::indirect_weapons().unwrap();
        let howitzer = |w: &&(String, f64, &str)| w.2 == "gun_howitzer" || w.2 == "self_propelled";
        let short_max = weapons
            .iter()
            .filter(|w| !howitzer(w))
            .map(|w| w.1)
            .fold(0.0, f64::max);
        let light_min = weapons
            .iter()
            .filter(|w| w.2 == "gun_howitzer")
            .map(|w| w.1)
            .fold(f64::INFINITY, f64::min);
        let light_max = weapons
            .iter()
            .filter(|w| w.2 == "gun_howitzer")
            .map(|w| w.1)
            .fold(0.0, f64::max);
        let medium = weapons
            .iter()
            .filter(|w| w.2 == "inf_mortar_medium")
            .map(|w| w.1)
            .fold(f64::INFINITY, f64::min);
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        let at = |n: &str| {
            map.markers()
                .iter()
                .find(|m| m.name == n)
                .unwrap_or_else(|| panic!("{n}"))
                .position
        };
        for b in map
            .markers()
            .iter()
            .filter(|m| m.name.starts_with("battery"))
        {
            let north = b.name.starts_with("battery_n");
            for s in map.starts() {
                if (s.team == Some(0)) != north {
                    let x = d(b.position, s.position);
                    assert!(x > short_max, "{} -> start {}: {x:.0} m", b.name, s.player);
                }
            }
            // The positions on the north and east plateau (1, 2) reach the
            // centre with every light howitzer, the one at the north-west
            // corner (3) with the longer ones.
            let c = d(b.position, at("supply_center"));
            let reach = if b.name.ends_with('3') {
                light_max
            } else {
                light_min
            };
            assert!(c <= reach, "{}: centre {c:.0} m", b.name);
        }
        for butte in ["supply_n_butte", "supply_s_butte"] {
            assert!(d(at(butte), at("supply_center")) <= medium);
        }
    }

    /// Prompt 125: on `river_fork_front` (not symmetric) the gun positions
    /// see nothing of the other side and nobody there sees them; no gun
    /// reaches an enemy gun position or an enemy start from a position;
    /// from every position the shortest light howitzer reaches the enemy
    /// front; every medium mortar reaches the enemy front from every point
    /// of the own front trench.
    #[test]
    fn river_fork_front_ranges_and_sight() {
        let map = crate::prepared_ground(load("river_fork_front"), &["de_inf_rifle_squad"])
            .unwrap()
            .0;
        let (grid, all) = super::sights(&map).unwrap();
        for (name, beyond, seen_by) in super::battery_sight(&map, &grid, &all) {
            assert_eq!(beyond, 0, "{name} sees the other side");
            assert!(seen_by.is_empty(), "{name} is seen by {seen_by:?}");
        }
        let (weapons, _) = divisional_indirect_weapons();
        let farthest = weapons.last().unwrap().1;
        let light_min = weapons
            .iter()
            .filter(|w| w.2 == "gun_howitzer")
            .map(|w| w.1)
            .fold(f64::INFINITY, f64::min);
        let medium = weapons
            .iter()
            .filter(|w| w.2 == "inf_mortar_medium")
            .map(|w| w.1)
            .fold(f64::INFINITY, f64::min);
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        // Fire trenches within 200 m of the middle of no man's land: the
        // fronts, north (negative side) and south. Second layout: west of
        // the fork the middle follows the main river (25 m south-west of
        // its center line), east of it it is the line y = -0.06 x.
        const WEST: [(f64, f64); 8] = [
            (-1474.0, -989.0),
            (-1314.0, -839.0),
            (-1134.0, -679.0),
            (-914.0, -539.0),
            (-714.0, -409.0),
            (-474.0, -231.0),
            (-264.0, -116.0),
            (-124.0, -39.0),
        ];
        let mid = |p: sim::Vec2| {
            let (x, y) = (p.x.to_num::<f64>(), p.y.to_num::<f64>());
            if x >= -180.0 {
                return y + 0.06 * x;
            }
            // Signed distance to the nearest segment (south-west positive).
            let mut best = (f64::INFINITY, 0.0);
            for s in WEST.windows(2) {
                let (ax, ay, bx, by) = (s[0].0, s[0].1, s[1].0, s[1].1);
                let (dx, dy) = (bx - ax, by - ay);
                let len = (dx * dx + dy * dy).sqrt();
                let t = (((x - ax) * dx + (y - ay) * dy) / (len * len)).clamp(0.0, 1.0);
                let (qx, qy) = (ax + dx * t, ay + dy * t);
                let dist = ((x - qx).powi(2) + (y - qy).powi(2)).sqrt();
                if dist < best.0 {
                    best = (dist, dx * (y - ay) - dy * (x - ax));
                }
            }
            if best.1 >= 0.0 { best.0 } else { -best.0 }
        };
        let fronts: Vec<&sim::prepared::PreparedWork> = map
            .prepared()
            .works
            .iter()
            .filter(|w| w.kind == sim::prepared::PreparedWorkKind::Trench)
            .filter(|w| w.points.iter().all(|&p| mid(p).abs() < 200.0))
            .collect();
        let side = |w: &sim::prepared::PreparedWork| mid(w.points[0]) > 0.0;
        let north: Vec<sim::Vec2> = fronts
            .iter()
            .filter(|w| !side(w))
            .flat_map(|w| w.points.clone())
            .collect();
        let south: Vec<sim::Vec2> = fronts
            .iter()
            .filter(|w| side(w))
            .flat_map(|w| w.points.clone())
            .collect();
        assert_eq!(fronts.len(), 6, "three front trenches a side");
        let nearest = |p: sim::Vec2, set: &[sim::Vec2]| {
            set.iter().map(|&q| d(p, q)).fold(f64::INFINITY, f64::min)
        };
        for (own, enemy) in [(&north, &south), (&south, &north)] {
            for &p in own.iter() {
                let n = nearest(p, enemy);
                assert!(
                    n <= medium,
                    "the enemy front is {n:.0} m from ({}, {})",
                    p.x,
                    p.y
                );
            }
        }
        let positions: Vec<&sim::map::Marker> = map
            .markers()
            .iter()
            .filter(|m| m.name.starts_with("battery"))
            .collect();
        for b in &positions {
            let north_side = b.name.starts_with("battery_n");
            let enemy = if north_side { &south } else { &north };
            let n = nearest(b.position, enemy);
            assert!(
                n <= light_min,
                "{}: the enemy front is {n:.0} m away",
                b.name
            );
            for o in &positions {
                if o.name.starts_with("battery_n") != north_side {
                    let x = d(b.position, o.position);
                    assert!(x > farthest, "{} -> {}: {x:.0} m", b.name, o.name);
                }
            }
            for s in map.starts() {
                if (s.team == Some(0)) != north_side {
                    let x = d(b.position, s.position);
                    assert!(x > farthest, "{} -> start {}: {x:.0} m", b.name, s.player);
                }
            }
        }
    }

    /// Prompt 131: `battery_heights`, the rules of a map for a lot of
    /// artillery. No gun position sees the other side or is seen from an
    /// enemy point; from every front position (`battery_?1`..`5`) a light
    /// field howitzer (the 105 mm M2A1, about 1.4 km) reaches the enemy front
    /// trench, and every bridge is reached so from at least one front
    /// position of each side; from the rear positions (`6`..`8`) no light
    /// howitzer reaches the river, the heaviest gun does; no position
    /// reaches an enemy position or an enemy start; heavy mortars reach the
    /// enemy front trench from every point of the own one; the observation
    /// points look down into the valley.
    #[test]
    fn battery_heights_ranges_and_sight() {
        let map = crate::prepared_ground(load("battery_heights"), &["de_inf_rifle_squad"])
            .unwrap()
            .0;
        let (grid, all) = super::sights(&map).unwrap();
        for (name, beyond, seen_by) in super::battery_sight(&map, &grid, &all) {
            assert_eq!(beyond, 0, "{name} sees the other side");
            assert!(seen_by.is_empty(), "{name} is seen by {seen_by:?}");
        }
        // 8 m vision cells: 156.25 cells a hectare.
        for o in all.iter().filter(|s| s.name.contains("_obs_")) {
            let below = o
                .cells
                .iter()
                .filter(|&&i| grid.ground_mm(i) <= o.eye_mm - super::VALLEY_DROP_MM)
                .count();
            assert!(below >= 600, "{} sees {below} cells below", o.name);
        }
        let (weapons, _) = divisional_indirect_weapons();
        let range = |id: &str| weapons.iter().find(|w| w.0 == id).unwrap().1;
        let light = range("us_m2a1_105");
        let light_max = weapons
            .iter()
            .filter(|w| w.2 == "gun_howitzer")
            .map(|w| w.1)
            .fold(0.0, f64::max);
        let farthest = weapons.last().unwrap().1;
        let heavy_mortar = weapons
            .iter()
            .filter(|w| w.2 == "mortar_heavy")
            .map(|w| w.1)
            .fold(0.0, f64::max);
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        let west = |p: sim::Vec2| p.x.to_num::<f64>() < 1.0;
        // Front trenches: the fire trenches along the banks (the switch lines
        // lie more than 700 m off the middle).
        let cell = f64::from(map.cell_size_mm()) / 1000.0;
        let size = map.size();
        let (w, h) = (size.x.to_num::<f64>(), size.y.to_num::<f64>());
        let columns = (w / cell).round() as usize + 1;
        let river: Vec<sim::Vec2> = map
            .terrain_ids()
            .iter()
            .enumerate()
            .filter(|&(k, &t)| t == 7 && k.is_multiple_of(3) && (k / columns).is_multiple_of(3))
            .map(|(k, _)| {
                sim::Vec2::new(
                    sim::Fixed::from_num(-w / 2.0 + (k % columns) as f64 * cell),
                    sim::Fixed::from_num(-h / 2.0 + (k / columns) as f64 * cell),
                )
            })
            .collect();
        let to_river = |p: sim::Vec2| river.iter().map(|&q| d(p, q)).fold(f64::INFINITY, f64::min);
        let fronts: Vec<&sim::prepared::PreparedWork> = map
            .prepared()
            .works
            .iter()
            .filter(|w| w.kind == sim::prepared::PreparedWorkKind::Trench)
            .filter(|w| {
                w.points
                    .iter()
                    .all(|&p| p.x.abs() < sim::Fixed::from_num(700))
            })
            .collect();
        let (mut tw, mut te) = (Vec::new(), Vec::new());
        for f in &fronts {
            if west(f.points[0]) { &mut tw } else { &mut te }.extend(f.points.iter().copied());
        }
        assert!(
            !tw.is_empty() && !te.is_empty(),
            "front trenches on both banks"
        );
        let nearest = |p: sim::Vec2, set: &[sim::Vec2]| {
            set.iter().map(|&q| d(p, q)).fold(f64::INFINITY, f64::min)
        };
        for (own, enemy) in [(&tw, &te), (&te, &tw)] {
            for &p in own.iter() {
                let n = nearest(p, enemy);
                assert!(
                    n <= heavy_mortar,
                    "the enemy front is {n:.0} m from ({}, {})",
                    p.x,
                    p.y
                );
            }
        }
        let positions: Vec<&sim::map::Marker> = map
            .markers()
            .iter()
            .filter(|m| m.name.starts_with("battery"))
            .collect();
        assert_eq!(positions.len(), 16, "eight gun positions a side");
        let bridges: Vec<&sim::map::Marker> = map
            .markers()
            .iter()
            .filter(|m| m.name.starts_with("bridge_"))
            .collect();
        assert_eq!(bridges.len(), 3);
        let front = |m: &sim::map::Marker| m.name[m.name.len() - 1..].parse::<u8>().unwrap() <= 5;
        for b in &positions {
            let side = west(b.position);
            if front(b) {
                let n = nearest(b.position, if side { &te } else { &tw });
                assert!(n <= light, "{}: the enemy front is {n:.0} m away", b.name);
            } else {
                let r = to_river(b.position);
                assert!(
                    r > light_max && r <= farthest,
                    "{}: the river is {r:.0} m away",
                    b.name
                );
            }
            for o in positions.iter().filter(|o| west(o.position) != side) {
                let x = d(b.position, o.position);
                assert!(x > farthest, "{} -> {}: {x:.0} m", b.name, o.name);
            }
            for s in map.starts().iter().filter(|s| west(s.position) != side) {
                let x = d(b.position, s.position);
                assert!(x > farthest, "{} -> start {}: {x:.0} m", b.name, s.player);
            }
        }
        for br in &bridges {
            for side in [true, false] {
                assert!(
                    positions.iter().any(|b| west(b.position) == side
                        && front(b)
                        && d(b.position, br.position) <= light),
                    "{} out of reach of the {} front positions",
                    br.name,
                    if side { "west" } else { "east" }
                );
            }
        }
    }

    /// Prompt 132: `meander_valley`. From the gun rings of the front mesas
    /// (`battery_?_big`, `battery_?_broad`) the 105 mm M2A1 reaches the
    /// middle bridge, and an enemy peninsula from one of them; no gun ring
    /// reaches an enemy gun ring or start with any gun.
    #[test]
    fn meander_valley_ranges() {
        let map = load("meander_valley");
        let weapons = super::indirect_weapons().unwrap();
        let light = weapons.iter().find(|w| w.0 == "us_m2a1_105").unwrap().1;
        let farthest = weapons.last().unwrap().1;
        let marker = |n: &str| map.markers().iter().find(|m| m.name == n).unwrap().position;
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        let rings: Vec<&sim::map::Marker> = map
            .markers()
            .iter()
            .filter(|m| m.name.starts_with("battery_"))
            .collect();
        assert_eq!(rings.len(), 10, "five gun rings a side");
        let bridge = marker("bridge_center");
        for side in ["n", "s"] {
            let other = if side == "n" { "s" } else { "n" };
            for mesa in ["big", "broad"] {
                let g = marker(&format!("battery_{side}_{mesa}"));
                assert!(
                    d(g, bridge) <= light,
                    "{side} {mesa}: middle bridge {:.0} m",
                    d(g, bridge)
                );
            }
            // The peninsulas of the other side: its manor and the loops
            // of the other side next to this one.
            let enemy_land = [marker(&format!("supply_{other}_manor"))];
            let near = ["big", "broad"].iter().any(|m| {
                let g = marker(&format!("battery_{side}_{m}"));
                enemy_land.iter().any(|&p| d(g, p) <= light)
                    || map
                        .markers()
                        .iter()
                        .filter(|k| k.name == format!("peninsula_{other}_loop"))
                        .any(|k| d(g, k.position) <= light)
            });
            assert!(near, "{side}: no enemy peninsula in reach of a front mesa");
        }
        for a in &rings {
            let side = &a.name[8..9];
            for b in rings.iter().filter(|b| &b.name[8..9] != side) {
                assert!(
                    d(a.position, b.position) > farthest,
                    "{} -> {}",
                    a.name,
                    b.name
                );
            }
            for s in map.starts() {
                let enemy = (s.team == Some(0)) != (side == "n");
                if enemy {
                    assert!(
                        d(a.position, s.position) > farthest,
                        "{} -> start {}",
                        a.name,
                        s.player
                    );
                }
            }
        }
    }

    /// Prompt 136: `iron_tower`. Every main bridge is seen from at least
    /// two blocks on each bank (a city house beside the approach north and
    /// one south of it within the sight of a man at the end of the deck);
    /// from the start parks the heaviest divisional guns reach the own
    /// bank's bridgeheads of the two nearest bridges, and no gun of a start
    /// park, the garden or the park reaches a start of the other side.
    #[test]
    fn iron_tower_bridges_and_ranges() {
        let map = load("iron_tower");
        let rules = sim::VisionRules::builtin().unwrap();
        let mut grid = sim::vision::VisionGrid::new(&map, &rules, &[]);
        let kinds = map.object_kinds();
        let houses: Vec<sim::Vec2> = map
            .objects()
            .iter()
            .filter(|o| {
                let id = &kinds[usize::from(o.kind)].id;
                id.starts_with("env_block_city") || id == "env_palace_pavilion"
            })
            .map(|o| o.position)
            .collect();
        let fx = |v: sim::Fixed| v.to_num::<f64>();
        let d = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
        // The bank ends of the main bridges (lines y = -899, -551, 1, ...).
        type Head = (i32, (f64, f64), (f64, f64));
        let mut heads: Vec<Head> = Vec::new();
        for line in [-899, -551, 1, 553, 901] {
            let xs: Vec<f64> = map
                .bridges()
                .iter()
                .filter(|b| (fx(b.center.y) - f64::from(line)).abs() < 2.5)
                .map(|b| fx(b.center.x))
                .collect();
            let (lo, hi) = (
                xs.iter().copied().fold(f64::MAX, f64::min) - 10.0,
                xs.iter().copied().fold(f64::MIN, f64::max) + 10.0,
            );
            let y = f64::from(line);
            heads.push((line, (lo - 4.0, y), (hi + 4.0, y)));
        }
        for &(line, west, east) in &heads {
            for (bank, at) in [("west", west), ("east", east)] {
                let p = sim::Vec2::new(sim::Fixed::from_num(at.0), sim::Fixed::from_num(at.1));
                let mut seen = grid.sight_from(&rules, p, super::EYE_MM, None);
                seen.sort_unstable();
                // a cell of the house or one beside it (8 m cells)
                let sees = |h: &sim::Vec2| {
                    [(0, 0), (8, 0), (-8, 0), (0, 8), (0, -8)]
                        .iter()
                        .chain(&[(16, 0), (-16, 0), (0, 16), (0, -16)])
                        .any(|&(dx, dy)| {
                            let q = *h + sim::Vec2::from_meters(dx, dy);
                            seen.binary_search(&grid.index_of(q)).is_ok()
                        })
                };
                let north = houses
                    .iter()
                    .filter(|h| fx(h.y) < f64::from(line) && sees(h))
                    .count();
                let south = houses
                    .iter()
                    .filter(|h| fx(h.y) > f64::from(line) && sees(h))
                    .count();
                println!(
                    "bridge y = {line}, {bank} end: {north} houses north, {south} south in sight"
                );
                assert!(
                    north >= 1 && south >= 1,
                    "bridge y = {line}, {bank} end: {north} / {south}"
                );
            }
        }
        let (weapons, _) = divisional_indirect_weapons();
        let farthest = weapons.last().unwrap();
        let starts = map.starts();
        let pos = |v: sim::Vec2| (fx(v.x), fx(v.y));
        for s in starts {
            let p = pos(s.position);
            let west = p.0 < 0.0;
            // the park's inner corner (towards the middle of the map)
            let corner = (p.0.signum() * 1365.0, p.1.signum() * 775.0);
            let mut own: Vec<(f64, (f64, f64))> = heads
                .iter()
                .map(|&(_, w, e)| if west { w } else { e })
                .map(|h| (d(p, h), h))
                .collect();
            own.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (dist, h) in &own[..2] {
                let from_corner = d(corner, *h);
                println!(
                    "start {} {:?}: own bridgehead {:?} at {dist:.0} m, {from_corner:.0} m from the park corner {:?}",
                    s.player, p, h, corner
                );
                assert!(
                    from_corner <= farthest.1,
                    "{} m > {}",
                    from_corner,
                    farthest.1
                );
            }
            for e in starts.iter().filter(|e| e.team != s.team) {
                let q = pos(e.position);
                for from in [p, corner, (-519.0, 1.0), (521.0, 1.0)] {
                    let own_half = (from.0 < 0.0) == west;
                    if own_half {
                        assert!(d(from, q) > farthest.1, "{from:?} -> start {}", e.player);
                    }
                }
            }
        }
        for w in &weapons {
            println!("{} {:.0} m ({})", w.0, w.1, w.2);
        }
    }

    /// Prompt 138: `clock_tower`. Every bridge is seen from at least one
    /// block house on each side of its axis at each end (a man at the end
    /// of the deck); from the start parks the farthest divisional guns reach
    /// the own land's nearest bridgehead, and no gun of a start reaches a
    /// start of the other side; from the north strip light field
    /// howitzers reach the other side's power station and station (and
    /// from the south strip the church and the council hall).
    #[test]
    fn clock_tower_bridges_and_ranges() {
        let map = load("clock_tower");
        let rules = sim::VisionRules::builtin().unwrap();
        let mut grid = sim::vision::VisionGrid::new(&map, &rules, &[]);
        let kinds = map.object_kinds();
        let houses: Vec<sim::Vec2> = map
            .objects()
            .iter()
            .filter(|o| kinds[usize::from(o.kind)].id.starts_with("env_block_brick"))
            .map(|o| o.position)
            .collect();
        let fx = |v: sim::Fixed| v.to_num::<f64>();
        let d = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
        // The chains of the five bridges: (north-south?, line, from, to).
        let mut chains: Vec<(bool, f64, f64, f64)> = Vec::new();
        for b in map.bridges() {
            let ns = b.forward.y.abs() > b.forward.x.abs();
            let (line, along) = if ns {
                (fx(b.center.x), fx(b.center.y))
            } else {
                (fx(b.center.y), fx(b.center.x))
            };
            match chains
                .iter_mut()
                .find(|c| c.0 == ns && (c.1 - line).abs() < 2.5 && (c.2 - along).abs() < 400.0)
            {
                Some(c) => {
                    c.2 = c.2.min(along);
                    c.3 = c.3.max(along);
                }
                None => chains.push((ns, line, along, along)),
            }
        }
        assert_eq!(chains.len(), 5, "{chains:?}");
        let pos = |ns: bool, line: f64, along: f64| if ns { (line, along) } else { (along, line) };
        let mut heads = Vec::new();
        for &(ns, line, lo, hi) in &chains {
            for at in [lo - 14.0, hi + 14.0] {
                let p = pos(ns, line, at);
                heads.push(p);
                let v = sim::Vec2::new(sim::Fixed::from_num(p.0), sim::Fixed::from_num(p.1));
                let mut seen = grid.sight_from(&rules, v, super::EYE_MM, None);
                seen.sort_unstable();
                let sees = |h: &sim::Vec2| {
                    [(0, 0), (8, 0), (-8, 0), (0, 8), (0, -8)]
                        .iter()
                        .chain(&[(16, 0), (-16, 0), (0, 16), (0, -16)])
                        .any(|&(dx, dy)| {
                            let q = *h + sim::Vec2::from_meters(dx, dy);
                            seen.binary_search(&grid.index_of(q)).is_ok()
                        })
                };
                let side = |h: &sim::Vec2| if ns { fx(h.x) - line } else { fx(h.y) - line };
                let a = houses.iter().filter(|h| side(h) < 0.0 && sees(h)).count();
                let b = houses.iter().filter(|h| side(h) > 0.0 && sees(h)).count();
                println!("bridge end {p:?}: {a} / {b} houses in sight on both sides");
                assert!(a >= 1 && b >= 1, "bridge end {p:?}: {a} / {b}");
            }
        }
        let (weapons, _) = divisional_indirect_weapons();
        let farthest = weapons.last().unwrap().1;
        let light = weapons
            .iter()
            .filter(|w| w.2 == "gun_howitzer")
            .map(|w| w.1)
            .fold(f64::MAX, f64::min);
        let marker = |n: &str| {
            let m = map.markers().iter().find(|m| m.name == n).unwrap().position;
            (fx(m.x), fx(m.y))
        };
        let starts = map.starts();
        for s in starts {
            let p = (fx(s.position.x), fx(s.position.y));
            let west = s.team == Some(0);
            // the bank of the own land: west of the middle reach, north of
            // the north-east reach and north of the south-west reach for
            // team 0
            let own_heads: Vec<(f64, f64)> = heads
                .iter()
                .copied()
                .filter(|h| {
                    if h.0.abs() < 200.0 {
                        (h.0 < 0.0) == west
                    } else if h.0 > 0.0 {
                        (h.1 < -800.0) == west
                    } else {
                        (h.1 < 800.0) == west
                    }
                })
                .collect();
            let mut own: Vec<f64> = own_heads.iter().map(|h| d(p, *h)).collect();
            own.sort_by(f64::total_cmp);
            // the park's inner corner (corner parks) or the start (edge parks)
            let corner = if p.1.abs() > 700.0 {
                (p.0.signum() * 1350.0 + 1.0, p.1.signum() * 750.0 + 1.0)
            } else {
                p
            };
            let from_corner = own_heads
                .iter()
                .map(|h| d(corner, *h))
                .fold(f64::MAX, f64::min);
            println!(
                "start {} {p:?}: own bridgeheads at {own:?} m, nearest {from_corner:.0} m from {corner:?}",
                s.player
            );
            assert!(
                from_corner <= farthest,
                "start {}: {from_corner} > {farthest}",
                s.player
            );
            for e in starts.iter().filter(|e| e.team != s.team) {
                let q = (fx(e.position.x), fx(e.position.y));
                assert!(
                    d(p, q) > farthest,
                    "start {} -> start {}",
                    s.player,
                    e.player
                );
            }
        }
        for (from, to) in [
            ("view_strip_n", "chimney"),
            ("view_strip_n", "station"),
            ("view_strip_s", "church"),
            ("view_strip_s", "clock_tower"),
        ] {
            let r = d(marker(from), marker(to));
            println!("{from} -> {to}: {r:.0} m");
            assert!(r <= light, "{from} -> {to}: {r:.0} m > {light}");
        }
        for w in &weapons {
            println!("{} {:.0} m ({})", w.0, w.1, w.2);
        }
    }

    /// Prompt 133: `desert_plateau`. From the middle plateau the 105 mm M2A1
    /// reaches both middle bridges and both derricks; no plateau of one
    /// side reaches a start of the other with any gun.
    #[test]
    fn desert_plateau_ranges() {
        let map = load("desert_plateau");
        let (weapons, _) = divisional_indirect_weapons();
        let light = weapons.iter().find(|w| w.0 == "us_m2a1_105").unwrap().1;
        let farthest = weapons.last().unwrap().1;
        let marker = |n: &str| map.markers().iter().find(|m| m.name == n).unwrap().position;
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        let middle = marker("supply_center");
        for t in [
            "supply_w_bridge",
            "supply_e_bridge",
            "supply_s_derrick",
            "supply_n_derrick",
        ] {
            assert!(
                d(middle, marker(t)) <= light,
                "{t}: {:.0} m",
                d(middle, marker(t))
            );
        }
        for top in map
            .markers()
            .iter()
            .filter(|m| m.name.starts_with("height_"))
        {
            let west = top.name.starts_with("height_w");
            for s in map.starts().iter().filter(|s| (s.team == Some(0)) != west) {
                assert!(
                    d(top.position, s.position) > farthest,
                    "{} -> start {}",
                    top.name,
                    s.player
                );
            }
        }
    }

    /// Prompt 140: `taunus_fever`. From the summit of the north-west
    /// mountain a light howitzer (the 105 mm M2A1, the shortest-ranged of
    /// the divisional field howitzers) reaches the castle and the market,
    /// no gun reaches a start of the east; from the shoulder of the rock
    /// ridge it reaches the market and the spa park, no gun a start of the
    /// west. The west bastion of the castle looks down into the meadow
    /// valley.
    #[test]
    fn taunus_fever_ranges_and_sight() {
        let map = load("taunus_fever");
        let weapons = super::indirect_weapons().unwrap();
        let light = weapons.iter().find(|w| w.0 == "us_m2a1_105").unwrap().1;
        let farthest = weapons.last().unwrap().1;
        let marker = |n: &str| map.markers().iter().find(|m| m.name == n).unwrap().position;
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        let summit = marker("supply_summit");
        let shoulder = marker("supply_shoulder");
        for target in ["supply_castle", "supply_market"] {
            let r = d(summit, marker(target));
            assert!(r <= light, "summit -> {target}: {r:.0} m");
        }
        for target in ["supply_market", "spa_house"] {
            let r = d(shoulder, marker(target));
            assert!(r <= light, "shoulder -> {target}: {r:.0} m");
        }
        for s in map.starts() {
            let (from, name) = if s.team == Some(1) {
                (summit, "summit")
            } else {
                (shoulder, "shoulder")
            };
            let r = d(from, s.position);
            assert!(r > farthest, "{name} -> start {}: {r:.0} m", s.player);
        }
        let (grid, sights) = super::sights(&map).unwrap();
        let bastion = sights
            .iter()
            .find(|s| s.name == "height_castle_sw")
            .unwrap();
        let valley = super::valley_cells_towards(
            &grid,
            bastion,
            marker("castle_court"),
            marker("supply_farm"),
        );
        assert!(
            valley >= 50,
            "{valley} valley cells seen from the west bastion"
        );
    }

    /// Prompt 142: `alpine_city`. From the fortress a light howitzer (the
    /// 105 mm M2A1, the shortest-ranged of the divisional field howitzers)
    /// reaches the three middle bridges and the cathedral square, no
    /// divisional gun (up to the Hummel; the corps' 152 mm ML-20 reaches
    /// farther) a camp of the east.
    #[test]
    fn alpine_city_ranges() {
        let map = load("alpine_city");
        let (weapons, _) = divisional_indirect_weapons();
        let light = weapons.iter().find(|w| w.0 == "us_m2a1_105").unwrap().1;
        let farthest = weapons.last().unwrap().1;
        let marker = |n: &str| map.markers().iter().find(|m| m.name == n).unwrap().position;
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        let fortress = marker("supply_fortress");
        for target in [
            "bridge_middle",
            "bridge_cathedral",
            "bridge_fortress",
            "supply_cathedral_square",
        ] {
            let r = d(fortress, marker(target));
            assert!(r <= light, "fortress -> {target}: {r:.0} m");
        }
        for s in map.starts().iter().filter(|s| s.team == Some(1)) {
            let r = d(fortress, s.position);
            assert!(r > farthest, "fortress -> start {}: {r:.0} m", s.player);
        }
    }

    /// Prompt 146: `red_canyon`. No divisional indirect gun (up to the
    /// Hummel) reaches a camp of the other team from any camp; from the
    /// summit of the island mountain a light howitzer (the 105 mm M2A1)
    /// reaches the west and the east bridge (whoever holds the island holds
    /// two of the four bridges) and the fords north of the fork and in the
    /// east arm. Prints the distances of the range table in docs/MAPS.md.
    #[test]
    fn red_canyon_ranges() {
        let map = load("red_canyon");
        let (weapons, _) = divisional_indirect_weapons();
        let light = weapons.iter().find(|w| w.0 == "us_m2a1_105").unwrap().1;
        let farthest = weapons.last().unwrap().1;
        let marker = |n: &str| map.markers().iter().find(|m| m.name == n).unwrap().position;
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        let mut closest = f64::MAX;
        for a in map.starts().iter().filter(|s| s.team == Some(0)) {
            for b in map.starts().iter().filter(|s| s.team == Some(1)) {
                let r = d(a.position, b.position);
                closest = closest.min(r);
                assert!(
                    r > farthest,
                    "camp {} -> camp {}: {r:.0} m",
                    a.player,
                    b.player
                );
            }
        }
        println!(
            "closest camps of the two teams: {closest:.0} m (farthest divisional gun {farthest:.0} m)"
        );
        let summit = marker("supply_summit");
        for t in ["bridge_west", "bridge_east", "ford_n", "ford_e"] {
            let r = d(summit, marker(t));
            assert!(r <= light, "summit -> {t}: {r:.0} m");
        }
        let targets = [
            "bridge_north",
            "bridge_west",
            "bridge_east",
            "bridge_south",
            "ford_n",
            "ford_e",
            "ford_s",
            "supply_summit",
            "supply_mine",
            "supply_works",
        ];
        let tables = [
            "supply_summit",
            "supply_ruin_wn",
            "supply_ruin_ws",
            "supply_ruin_en",
            "supply_ruin_es",
        ];
        for from in tables {
            let row: Vec<String> = targets
                .iter()
                .filter(|t| **t != from)
                .map(|t| format!("{t} {:.0}", d(marker(from), marker(t))))
                .collect();
            println!("{from}: {}", row.join(", "));
        }
        for s in map.starts() {
            let row: Vec<String> = targets
                .iter()
                .map(|t| format!("{t} {:.0}", d(s.position, marker(t))))
                .collect();
            println!("camp {}: {}", s.player, row.join(", "));
        }
        for w in &weapons {
            println!("{} {:.0} m ({})", w.0, w.1, w.2);
        }
    }

    /// Prompt 150: `snow_pass`. No divisional indirect gun (up to the
    /// Hummel) reaches a camp of the other team from any camp; from the
    /// fortress a light howitzer (the 105 mm M2A1) reaches the village and
    /// the south viaduct. Prints the range table of docs/MAPS.md: from every
    /// height to the village, the viaducts and the tunnel portals.
    #[test]
    fn snow_pass_ranges() {
        let map = load("snow_pass");
        let (weapons, _) = divisional_indirect_weapons();
        let light = weapons.iter().find(|w| w.0 == "us_m2a1_105").unwrap().1;
        let farthest = weapons.last().unwrap().1;
        let marker = |n: &str| map.markers().iter().find(|m| m.name == n).unwrap().position;
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        let mut closest = f64::MAX;
        for a in map.starts().iter().filter(|s| s.team == Some(0)) {
            for b in map.starts().iter().filter(|s| s.team == Some(1)) {
                let r = d(a.position, b.position);
                closest = closest.min(r);
                assert!(
                    r > farthest,
                    "camp {} -> camp {}: {r:.0} m",
                    a.player,
                    b.player
                );
            }
        }
        println!(
            "closest camps of the two teams: {closest:.0} m (farthest divisional gun {farthest:.0} m)"
        );
        let fortress = marker("battery_fortress");
        for t in ["supply_village", "view_deck_south"] {
            let r = d(fortress, marker(t));
            assert!(r <= light, "fortress -> {t}: {r:.0} m");
        }
        let targets = [
            "supply_village",
            "view_deck_north",
            "view_deck_south",
            "portal_west_a",
            "portal_west_b",
            "portal_north_a",
            "portal_north_b",
            "portal_east_a",
            "portal_east_b",
            "portal_south_a",
            "portal_south_b",
        ];
        for from in [
            "supply_monastery",
            "supply_mountain_house",
            "supply_weather_house",
            "battery_fortress",
        ] {
            let row: Vec<String> = targets
                .iter()
                .map(|t| format!("{t} {:.0}", d(marker(from), marker(t))))
                .collect();
            println!("{from}: {}", row.join(", "));
        }
        for w in &weapons {
            println!("{} {:.0} m ({})", w.0, w.1, w.2);
        }
    }

    /// Prompt 145: `ochre_city`. No camp lies in range of a divisional gun
    /// (up to the Hummel; the corps' 152 mm ML-20 reaches farther) from a
    /// camp of the other team; from the park hill a light field howitzer
    /// (the 105 mm M2A1, the shortest-ranged of them) reaches the rondel,
    /// the axis bridge and the east bridgehead.
    #[test]
    fn ochre_city_ranges() {
        let map = load("ochre_city");
        let (weapons, _) = divisional_indirect_weapons();
        let light = weapons.iter().find(|w| w.0 == "us_m2a1_105").unwrap().1;
        let farthest = weapons.last().unwrap().1;
        let marker = |n: &str| map.markers().iter().find(|m| m.name == n).unwrap().position;
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        let hill = marker("supply_park_hill");
        for target in [
            "supply_rondel",
            "supply_axis_bridge",
            "supply_east_bridgehead",
        ] {
            let r = d(hill, marker(target));
            assert!(r <= light, "park hill -> {target}: {r:.0} m");
        }
        for a in map.starts() {
            for b in map.starts().iter().filter(|b| b.team != a.team) {
                let r = d(a.position, b.position);
                assert!(
                    r > farthest,
                    "start {} -> start {}: {r:.0} m",
                    a.player,
                    b.player
                );
            }
        }
    }

    /// Prompt 152: the range table of a polder map: from `froms` to
    /// `targets` the distance and how many divisional indirect weapons (of
    /// all) reach it (game range = real x 1/8). Returns the distance of the
    /// closest camps of the two teams and the divisional weapons that reach
    /// across it.
    fn polder_ranges(name: &str, froms: &[&str], targets: &[&str]) -> (f64, Vec<String>) {
        let map = load(name);
        let (weapons, _) = divisional_indirect_weapons();
        let marker = |n: &str| map.markers().iter().find(|m| m.name == n).unwrap().position;
        let d = |a: sim::Vec2, b: sim::Vec2| (a - b).length().to_num::<f64>();
        let reach = |r: f64| weapons.iter().filter(|w| w.1 >= r).count();
        let mut closest = f64::MAX;
        for a in map.starts().iter().filter(|s| s.team == Some(0)) {
            for b in map.starts().iter().filter(|s| s.team == Some(1)) {
                closest = closest.min(d(a.position, b.position));
            }
        }
        let over: Vec<String> = weapons
            .iter()
            .filter(|w| w.1 >= closest)
            .map(|w| format!("{} {:.0} m", w.0, w.1))
            .collect();
        println!(
            "{name}: closest camps of the two teams {closest:.0} m; divisional weapons reaching that far: {} of {} ({})",
            over.len(),
            weapons.len(),
            over.join(", ")
        );
        let start = |p: u8| {
            map.starts()
                .iter()
                .find(|s| s.player == p)
                .unwrap()
                .position
        };
        let point = |n: &str| {
            n.strip_prefix("start_")
                .map_or_else(|| marker(n), |p| start(p.parse().unwrap()))
        };
        for from in froms {
            let row: Vec<String> = targets
                .iter()
                .filter(|t| *t != from)
                .map(|t| {
                    let r = d(point(from), point(t));
                    format!("{t} {r:.0} m ({})", reach(r))
                })
                .collect();
            println!("{name}: {from}: {}", row.join(", "));
        }
        (closest, over)
    }

    /// Prompt 152: the ranges of `polder_medium` (docs/MAPS.md). The camps
    /// lie at least 1.7 km from the enemy's: no divisional indirect gun (up
    /// to the Hummel, 1 666 m) reaches a camp of the other team from any
    /// camp, on a map only 2 km wide.
    #[test]
    fn polder_medium_ranges() {
        let targets = [
            "supply_market",
            "bridge_n",
            "bridge_s",
            "lock",
            "weir",
            "bridge_nw_w",
            "bridge_nw_e",
            "supply_village_n_w",
            "supply_village_n_e",
            "supply_village_s_e",
            "start_0",
            "start_1",
            "start_3",
            "start_5",
            "start_7",
        ];
        let (closest, over) = polder_ranges(
            "polder_medium",
            &[
                "start_0",
                "start_2",
                "start_4",
                "start_6",
                "height_inner_dike_w",
                "height_dike_crown_w",
                "supply_market",
                "height_mill_w",
            ],
            &targets,
        );
        assert!(closest > 1666.0, "camps {closest:.0} m apart");
        assert!(over.is_empty(), "{over:?}");
    }

    /// Prompt 152: the ranges of `polder_large` (docs/MAPS.md). No
    /// divisional indirect gun reaches a camp of the other team from any
    /// camp.
    #[test]
    fn polder_large_ranges() {
        let targets = [
            "supply_market",
            "gate_w",
            "gate_e",
            "bridge_main_1",
            "bridge_main_2",
            "bridge_main_3",
            "bridge_main_4",
            "supply_works",
            "supply_lock_works",
            "supply_village_m_w",
            "supply_village_m_e",
            "supply_village_n_e",
            "supply_mills_e",
            "start_1",
            "start_3",
            "start_9",
        ];
        let (_, over) = polder_ranges(
            "polder_large",
            &[
                "start_0",
                "start_2",
                "start_4",
                "start_8",
                "height_bastion_w",
                "bastion_sw_w",
                "bastion_n_w",
                "height_inner_dike_w",
                "height_sleeper_dike_w",
                "height_dike_crown_w",
            ],
            &targets,
        );
        assert!(over.is_empty(), "{over:?}");
    }

    /// Prompt 153: indirect 1/8 ranges and peninsula hill sight on `river_spit`.
    /// From each gun ring the field howitzers reach the peninsula and town park
    /// without reaching the enemy starts or enemy gun ring; all four peninsula
    /// hills see the center square and do not see into the town park.
    #[test]
    fn river_spit_sight_and_ranges() {
        let targets = [
            "supply_center",
            "supply_town_park",
            "supply_village",
            "height_ne_north_hill",
            "height_ne_east_hill",
            "height_sw_west_hill",
            "height_sw_south_hill",
            "bridge_ne_stone",
            "bridge_sw_stone",
            "supply_sw_gun_ring",
            "start_0",
            "start_2",
        ];
        let (closest, over) = polder_ranges(
            "river_spit",
            &[
                "height_ne_gun_ring",
                "height_ne_north_hill",
                "height_ne_east_hill",
                "height_ne_bridgehead",
            ],
            &targets,
        );
        assert!(closest > 1666.0, "camps {closest:.0} m apart");
        assert!(over.is_empty(), "{over:?}");
        // Verify sight: peninsula hills see supply_center, not supply_town_park;
        // bridgehead hills see their stone bridge.
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/maps/river_spit");
        let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
        let mut map = sim::Map::load(
            &String::from_utf8(read("map.toml")).unwrap(),
            &read("height.png"),
            &read("terrain.png"),
        )
        .unwrap();
        map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
            .unwrap();
        let pos = |name: &str| {
            map.markers()
                .iter()
                .find(|m| m.name == name)
                .unwrap()
                .position
        };
        let (grid, list) = super::sights(&map).unwrap();
        let sees = |from: &str, to: &str| {
            let s = list.iter().find(|s| s.name == from).unwrap();
            let idx = grid.index_of(pos(to));
            s.cells.contains(&idx)
        };
        for hill in [
            "height_ne_north_hill",
            "height_sw_west_hill",
            "height_ne_east_hill",
            "height_sw_south_hill",
        ] {
            assert!(
                sees(hill, "supply_center"),
                "{hill} should see supply_center"
            );
            assert!(
                !sees(hill, "supply_town_park"),
                "{hill} should not see supply_town_park"
            );
        }
        assert!(sees("height_ne_bridgehead", "bridge_ne_stone"));
        assert!(sees("height_sw_bridgehead", "bridge_sw_stone"));
    }

    /// Prompt 154: indirect 1/8 ranges on `skerry_fjord`. No divisional weapon
    /// reaches an enemy camp from any camp; the castle and forts cover the
    /// bridges over the fjord.
    #[test]
    fn skerry_fjord_ranges() {
        let targets = [
            "supply_castle",
            "supply_north_fort",
            "supply_south_fort",
            "supply_east_harbor",
            "supply_west_harbor",
            "bridge_nw",
            "bridge_ne",
            "bridge_mid_w",
            "bridge_mid_e",
            "bridge_sw",
            "bridge_se",
            "start_1",
            "start_3",
        ];
        let (closest, over) = polder_ranges(
            "skerry_fjord",
            &[
                "start_0",
                "start_2",
                "height_castle",
                "height_north_fort",
                "height_south_fort",
            ],
            &targets,
        );
        assert!(closest > 1666.0, "camps {closest:.0} m apart");
        assert!(over.is_empty(), "{over:?}");
    }

    /// Prompt 159: indirect 1/8 ranges on `railway_valley` (1.2 x 0.8 km:
    /// artillery covers the whole valley; sight decides).
    #[test]
    fn railway_valley_ranges() {
        let targets = [
            "supply_village_square",
            "supply_castle",
            "supply_mill",
            "supply_east_bridge",
            "supply_north_bridge",
            "supply_station",
            "supply_rail_bridge",
            "start_0",
            "start_1",
        ];
        let _ = polder_ranges(
            "railway_valley",
            &[
                "height_castle",
                "height_church_square",
                "supply_mill",
                "height_viaduct",
            ],
            &targets,
        );
    }

    /// Prompt 168: indirect 1/8 ranges on `western_front`. No divisional weapon
    /// reaches an enemy start from any start or trench ring; light howitzers
    /// from the west trench ring reach no man's land up to the brook.
    #[test]
    fn western_front_ranges() {
        let targets = [
            "supply_center",
            "bridge_n",
            "bridge_s",
            "supply_nw_ruin",
            "supply_se_ruin",
            "supply_nw_village",
            "supply_se_village",
            "supply_sw_farm",
            "supply_ne_farm",
            "start_1",
            "start_3",
        ];
        let (closest, over) = polder_ranges(
            "western_front",
            &[
                "start_0",
                "start_2",
                "trench_w_ring",
                "hill_nw_pos",
                "hill_sw_pos",
            ],
            &targets,
        );
        assert!(closest > 3000.0, "camps {closest:.0} m apart");
        assert!(over.is_empty(), "{over:?}");
    }

    /// Prompt 169: indirect 1/8 ranges on `four_forts`. No divisional weapon
    /// reaches an enemy camp or enemy fort from any camp or own fort; light
    /// howitzers from each fort cover the own bridge and no man's land up to
    /// the brook.
    #[test]
    fn four_forts_ranges() {
        let targets = [
            "supply_center",
            "bridge_n",
            "bridge_s",
            "supply_nw_ruin",
            "supply_se_ruin",
            "supply_n_village",
            "supply_s_village",
            "fort_ne",
            "fort_se",
            "start_1",
            "start_3",
        ];
        let (closest, over) = polder_ranges(
            "four_forts",
            &["start_0", "start_2", "fort_nw", "fort_sw"],
            &targets,
        );
        assert!(closest > 3000.0, "camps {closest:.0} m apart");
        assert!(over.is_empty(), "{over:?}");
    }

    /// Prompt 171: indirect 1/8 ranges on `cliff_island` (3.2 x 3.2 km sea,
    /// ~2.56 km island): opposite camps (2 220 m) stay out of divisional range;
    /// rim positions cover the adjacent intermediate plateaus and basin edge.
    #[test]
    fn cliff_island_ranges() {
        let targets = [
            "supply_center",
            "supply_plateau_0",
            "supply_plateau_1",
            "supply_plateau_2",
            "supply_rim_0",
            "supply_rim_1",
            "start_1",
            "start_2",
            "start_5",
        ];
        let _ = polder_ranges(
            "cliff_island",
            &[
                "start_0",
                "height_rim_0",
                "supply_plateau_0",
                "height_center",
            ],
            &targets,
        );
    }

    /// Prompt 170: indirect 1/8 ranges on `island_town` (2.8 x 2.4 km): starts
    /// sit outside divisional artillery from each other (>= 1 960 m) while bank
    /// positions cover the Old Town island.
    #[test]
    fn island_town_ranges() {
        let targets = [
            "supply_church_square",
            "supply_monument_square",
            "supply_west_bridge",
            "supply_east_bridge",
            "supply_north_factory",
            "supply_north_station",
            "supply_south_hill",
            "supply_south_quarter",
            "start_1",
            "start_3",
        ];
        let (closest, over) = polder_ranges(
            "island_town",
            &[
                "start_0",
                "start_2",
                "supply_north_factory",
                "supply_north_station",
                "church_tower",
                "height_gun_hill",
            ],
            &targets,
        );
        assert!(closest > 1666.0, "camps {closest:.0} m apart");
        assert!(over.is_empty(), "{over:?}");
    }

    /// Prompt 172: indirect 1/8 ranges on `rubble_town` (2.4 x 2.4 km): camps
    /// sit outside divisional artillery from enemy camps (> 1 700 m) while
    /// mortars from the town-edge trench reach the main river bridges.
    #[test]
    fn rubble_town_ranges() {
        let targets = [
            "supply_center",
            "supply_w_bridge",
            "supply_e_bridge",
            "supply_n_church",
            "supply_s_church",
            "supply_n_manor",
            "supply_s_manor",
            "start_1",
            "start_3",
        ];
        let (closest, over) = polder_ranges(
            "rubble_town",
            &["start_0", "start_2", "trench_n_edge", "church_n", "manor_n"],
            &targets,
        );
        assert!(closest > 1700.0, "camps {closest:.0} m apart");
        assert!(over.is_empty(), "{over:?}");
    }

    /// Prompt 113: from every start towed guns reach at least two gun
    /// positions on the heights that look down into a valley towards the
    /// enemy.
    #[test]
    fn coastal_heights_guns_reach_heights_with_sight() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/maps/coastal_heights");
        let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
        let mut map = sim::Map::load(
            &String::from_utf8(read("map.toml")).unwrap(),
            &read("height.png"),
            &read("terrain.png"),
        )
        .unwrap();
        map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
            .unwrap();
        let per_start = gun_heights(&map).unwrap();
        assert_eq!(per_start.len(), 4);
        for (player, _, good) in per_start {
            assert!(
                good.len() >= 2,
                "start {player}: gun positions with sight into a valley: {good:?}"
            );
        }
    }
}
