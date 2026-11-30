extends RefCounted
## Hands the single-player setup from the menu to `main.tscn` (prompt 027).
##
## Static, so it survives the scene change, like `lan/lan_match.gd`.
## `main.gd` takes `pending` and clears it.

const Language := preload("res://scenes/menu/language.gd")
const MENU_SCENE := "res://scenes/menu/main_menu.tscn"
const MAIN_SCENE := "res://scenes/main.tscn"
## Name of the map compiled into the simulation.
const BUILTIN_MAP := "test_small"

## Faction ids of the catalog with the translation keys of their display
## names. Names only: no insignia anywhere in the menus.
const FACTIONS: Dictionary[String, String] = {
	"de": "COMMON_FACTION_DE",
	"su": "COMMON_FACTION_SU",
	"us": "COMMON_FACTION_US",
	"uk": "COMMON_FACTION_UK",
}

## Computer opponents (prompt 024): difficulty id (`SimHost.ai_opponent`)
## with the key of its display name. "passive" gives no orders: its tanks
## only fire.
const OPPONENTS: Dictionary[String, String] = {
	"passive": "MATCH_OPPONENT_PASSIVE",
	"easy": "COMMON_DIFFICULTY_EASY",
	"normal": "COMMON_DIFFICULTY_NORMAL",
	"hard": "COMMON_DIFFICULTY_HARD",
}
const DEFAULT_OPPONENT := "normal"
## Short names of the difficulties for the slot lists (prompt 037).
const LEVEL_NAMES: Dictionary[String, String] = {
	"passive": "MATCH_LEVEL_PASSIVE", "easy": "COMMON_DIFFICULTY_EASY",
	"normal": "COMMON_DIFFICULTY_NORMAL", "hard": "COMMON_DIFFICULTY_HARD",
}
## Most players of a match (prompt 143: twelve; a map offers as many as it
## has starts).
const MAX_PLAYERS := 12
## Teams a slot can choose (prompt 143: up to six, e.g. 4 × 3 or 3 × 4).
const MAX_TEAMS := 6

## Game modes (prompt 023, `SimHost.mode`): base building with resources
## and production, or the fixed armies of the demo scenario (keys of the
## display names).
const MODES: Dictionary[String, String] = {
	"base": "MATCH_MODE_BASE",
	"battle": "MATCH_MODE_BATTLE",
}
const DEFAULT_MODE := "base"

## Weather and time of day (prompt 040, `SimHost.weather` / `daytime`):
## "" keeps the map's default (`weather` / `daytime` in map.toml). Values
## are translation keys.
const WEATHERS: Dictionary[String, String] = {
	"": "MATCH_MAP_DEFAULT",
	"clear": "MATCH_WEATHER_CLEAR",
	"overcast": "MATCH_WEATHER_OVERCAST",
	"rain": "MATCH_WEATHER_RAIN",
	"snow": "MATCH_WEATHER_SNOW",
	"fog": "MATCH_WEATHER_FOG",
}
const DAYTIMES: Dictionary[String, String] = {
	"": "MATCH_MAP_DEFAULT",
	"morning": "MATCH_DAYTIME_MORNING",
	"day": "MATCH_DAYTIME_DAY",
	"evening": "MATCH_DAYTIME_EVENING",
	"night": "MATCH_DAYTIME_NIGHT",
}

## The match to start: `map` (folder name in `data/maps/`, or BUILTIN_MAP for
## the compiled-in map), `biome` ("" = the map's), `factions` (faction id per
## player, local player first), `ai` (difficulty of the computer opponent,
## see OPPONENTS), `mode` (see MODES), `weather` and `daytime` (see
## WEATHERS, DAYTIMES). Empty when nothing is pending.
static var pending := {}
## The menu self-test that drives the whole flow, or null. While it runs,
## `main.gd` adds the match self-test only when `run_match_test` is set.
static var flow_test: Node = null
static var run_match_test := false
## Steps the last loading screen showed, for the self-test.
static var last_loading_steps: PackedStringArray = []


## Map preselected in the setup screens: 2.4 km with the starts 1.2 km
## apart, so the enemy does not open fire at once (the test maps keep their
## starts 120 m apart for tests and benchmarks).
const DEFAULT_MAP := "skirmish"


## Index of DEFAULT_MAP in `maps`, or 0 when it is missing.
static func default_map_index(maps: PackedStringArray) -> int:
	return maxi(Array(maps).find(DEFAULT_MAP), 0)


## Map folders found in `data/maps/` (sorted), the built-in map first.
static func available_maps() -> PackedStringArray:
	var maps: PackedStringArray = [BUILTIN_MAP]
	for map_name in GamePaths.map_names():
		if map_name != BUILTIN_MAP:
			maps.append(map_name)
	return maps


## Shown name of a map (prompt 081): its translation `MAP_<NAME>` in
## `locale/menu.csv` when there is one, else the folder name.
static func map_title(map_name: String) -> String:
	return Language.code_text("MAP_", map_name)


## Absolute folder of `map`, or "" for the built-in map.
static func map_dir(map_name: String) -> String:
	if map_name == BUILTIN_MAP or map_name.is_empty():
		return ""
	return GamePaths.map_dir(map_name)


## Size and biome of a map from its `map.toml`, for the setup screen.
static func describe_map(map_name: String) -> String:
	var path := GamePaths.map_dir(map_name).path_join("map.toml")
	var text := FileAccess.get_file_as_string(path)
	if text.is_empty():
		return ""
	var samples := Vector2i.ZERO
	var cell_mm := 0
	var biome := ""
	var weather := ""
	for line in text.split("\n"):
		var parts := line.split("=", true, 1)
		if parts.size() != 2:
			continue
		if line.begins_with("["):
			break
		var key := parts[0].strip_edges()
		var value := parts[1].strip_edges().trim_prefix("\"").trim_suffix("\"")
		match key:
			"samples":
				var counts := value.trim_prefix("[").trim_suffix("]").split(",")
				samples = Vector2i(int(counts[0]), int(counts[1] if counts.size() > 1 else counts[0]))
			"cell_size_mm":
				cell_mm = int(value)
			"biome":
				biome = Language.code_text("MATCH_BIOME_", value)
			"weather", "daytime":
				var shown := Language.code_text("MATCH_%s_" % key.to_upper(), value)  # l10n-ignore
				weather += (", " if not weather.is_empty() else "") + shown
	var size := ""
	if samples.x > 1 and samples.y > 1 and cell_mm > 0:
		var meters := (samples - Vector2i.ONE) * cell_mm / 1000
		size = "%d m × %d m" % [meters.x, meters.y] if maxi(meters.x, meters.y) < 1000 \
			else "%.1f km × %.1f km" % [meters.x / 1000.0, meters.y / 1000.0]
	return "%s%s%s" % [size, (", " + biome) if not biome.is_empty() else "", (", " + weather) if not weather.is_empty() else ""]


## The start layouts to choose from (prompt 182): dictionaries with
## `name` (`standard`, `random`, or a `[[variant]]` name) and `label` (the
## text of the choice); just the standard one for maps without variants.
static func variant_choices(map_name: String) -> Array[Dictionary]:
	var found: Array = SimHost.map_variants("" if map_name == BUILTIN_MAP else map_dir(map_name))
	var out: Array[Dictionary] = [{"name": "standard", "label": TranslationServer.translate("MATCH_VARIANT_STANDARD")}]
	if found.size() > 1:
		out.append({"name": "random", "label": TranslationServer.translate("MATCH_VARIANT_RANDOM")})
		for v: Dictionary in found.slice(1):
			out.append({"name": v["name"], "label": v["title"] if not String(v["title"]).is_empty() else v["name"]})
	return out


## A concrete start layout for `choice` in single player: `random` picks
## one of the map's layouts now (the match records the name, so replays
## and saves keep it); others stay.
static func resolve_variant(map_name: String, choice: String) -> String:
	if choice != "random":
		return choice
	var found: Array = SimHost.map_variants("" if map_name == BUILTIN_MAP else map_dir(map_name))
	if found.is_empty():
		return "standard"
	var pick: Dictionary = found[Time.get_ticks_usec() % found.size()]
	return pick["name"]


## Start positions of a map from its `map.toml` (prompt 037): dictionaries
## with `player` and `team` (the map's suggestion, else player % 2), by
## player. The built-in map has two.
static func map_starts(map_name: String) -> Array[Dictionary]:
	var starts: Array[Dictionary] = []
	var text := FileAccess.get_file_as_string(GamePaths.map_dir(map_name).path_join("map.toml"))
	var current: Dictionary = {}
	for line in text.split("\n"):
		var trimmed := line.strip_edges()
		if trimmed.begins_with("["):
			if not current.is_empty():
				starts.append(current)
			current = {"player": -1, "team": -1} if trimmed == "[[start]]" else {}
			continue
		var parts := trimmed.split("=", true, 1)
		if current.is_empty() or parts.size() != 2:
			continue
		var key := parts[0].strip_edges()
		if key == "player" or key == "team":
			current[key] = int(parts[1].strip_edges())
	if not current.is_empty():
		starts.append(current)
	starts.assign(starts.filter(func(s: Dictionary) -> bool: return s["player"] >= 0))
	if starts.is_empty():
		for p in 2:
			starts.append({"player": p, "team": p % 2})
	for s in starts:
		if s["team"] < 0:
			s["team"] = s["player"] % 2
	starts.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a["player"] < b["player"])
	return starts


## Purposes of maps (prompt 247, `tags` in map.toml, docs/MAPS.md "Map
## tags"): tag → translation key, in the order of `sim::MapTag::ALL`.
const MAP_TAGS: Dictionary[String, String] = {
	"multiplayer": "MAP_TAG_MULTIPLAYER",
	"mission": "MAP_TAG_MISSION",
	"demo": "MAP_TAG_DEMO",
	"learning": "MAP_TAG_LEARNING",
	"test": "MAP_TAG_TEST",
}


## The developer switch (prompt 247): maps tagged `test` are offered too.
## On in the settings (Interface tab) or with `--dev-maps`.
static func show_test_maps() -> bool:
	if OS.get_cmdline_user_args().has("--dev-maps"):
		return true
	var settings: GDScript = load("res://scenes/menu/settings.gd")
	settings.ensure_loaded()
	return bool(settings.get_value("show_test_maps"))


## Whether `map` is large enough that loading takes a while.
static func is_large(map_name: String) -> bool:
	return map_name != BUILTIN_MAP and describe_map(map_name).contains("km")
