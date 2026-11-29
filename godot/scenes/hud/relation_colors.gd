extends RefCounted
## Colors of own, allied and enemy units and markers (prompt 043), with
## palettes for color vision deficiencies. Static; the palette is the setting
## `color_palette` (`settings.gd`). Presentation only.
##
## [provisional] Palettes, from the Okabe-Ito set (distinct for the common
## deficiencies, also in grey):
##
## | Palette | Own | Ally | Enemy |
## |---|---|---|---|
## | `standard` | green | blue | red |
## | `red_green` (deuteranopia, protanopia) | sky blue | yellow | orange |
## | `blue_yellow` (tritanopia) | bluish green | reddish purple | vermilion |
##
## Neutral (supply points nobody holds) is pale grey in every palette.
##
## Minimap, health bars, base markers, supply points, mines, strike areas and the tint over
## other players' models use these; a palette change shows on the next match
## for tints set at its start.

const PALETTES: Array[String] = ["standard", "red_green", "blue_yellow"]
const COLORS := {
	"standard": [Color(0.35, 0.95, 0.4), Color(0.35, 0.6, 1.0), Color(1.0, 0.3, 0.22)],
	"red_green": [Color(0.34, 0.71, 0.91), Color(0.94, 0.89, 0.26), Color(0.9, 0.62, 0.0)],
	"blue_yellow": [Color(0.0, 0.75, 0.55), Color(0.8, 0.47, 0.65), Color(0.84, 0.37, 0.0)],
}

const NEUTRAL := Color(0.85, 0.85, 0.8)

## Prompt 143 [provisional]: one color per player for twelve players, by
## player id (player 1 red, player 2 blue, ...): the even players (team 1 of
## the maps) get red, yellow, purple, magenta, pink and white, the odd ones
## blue, orange, cyan, lime, turquoise and maroon. Picked from Sasha
## Trubetskoy's 20 distinct colors for the largest least distance (CIELAB
## ΔE ≥ 29) with every color at least ΔE 30 from grass, dirt, road, sand and
## mud and none too dark for the fog (`tools/player_colors.py`, the
## proposal sheet). Colors alone do not survive the common color vision
## deficiencies (several pairs fall below ΔE 6), so every place that shows
## a player color shows the player's number with it (1 to 12).
const PLAYER_COLORS: Array[Color] = [
	Color("#e6194b"), Color("#4363d8"), Color("#ffe119"), Color("#f58231"),
	Color("#911eb4"), Color("#42d4f4"), Color("#f032e6"), Color("#bfef45"),
	Color("#fabed4"), Color("#00e5c0"), Color("#ffffff"), Color("#800000"),
]

## Palette in use; set by `settings.gd` when settings apply.
static var palette := "standard"
## Prompt 143: `player` colors units and minimap dots by player
## (`PLAYER_COLORS`) instead of by relation (setting `unit_colors`).
static var by_player := false


static func own(alpha := 1.0) -> Color:
	return Color(COLORS[palette][0], alpha)


static func ally(alpha := 1.0) -> Color:
	return Color(COLORS[palette][1], alpha)


static func enemy(alpha := 1.0) -> Color:
	return Color(COLORS[palette][2], alpha)


## Neutral markers (supply points nobody holds, prompt 107): a pale grey in
## every palette.
static func neutral(alpha := 1.0) -> Color:
	return Color(NEUTRAL, alpha)


## Color of `player` seen by `me` (`relation`: 1 = ally, as `SimHost.relation`);
## the player's own color with `by_player` (prompt 143).
static func of(player: int, me: int, relation: int, alpha := 1.0) -> Color:
	if by_player:
		return player_color(player, alpha)
	if player == me:
		return own(alpha)
	return ally(alpha) if relation == 1 else enemy(alpha)


## The color of player `id` (prompt 143), whatever the setting: lobby slots,
## the player list, the result screen and the minimap's start numbers.
static func player_color(id: int, alpha := 1.0) -> Color:
	return Color(PLAYER_COLORS[posmod(id, PLAYER_COLORS.size())], alpha)


## Dark or light text that reads on `color` (the number on a player mark).
static func text_on(color: Color) -> Color:
	return Color(0.05, 0.05, 0.05) if color.get_luminance() > 0.45 else Color(0.97, 0.97, 0.95)


## `standard` in the standard palette (each view keeps its tuned shade),
## otherwise the palette's own color with the alpha of `standard`.
static func own_or(standard: Color) -> Color:
	return standard if palette == "standard" else own(standard.a)


static func ally_or(standard: Color) -> Color:
	return standard if palette == "standard" else ally(standard.a)


static func enemy_or(standard: Color) -> Color:
	return standard if palette == "standard" else enemy(standard.a)


## Heavy / light cover colors (prompt 233), palette-aware for color vision
## deficiencies.
static func cover_heavy(alpha := 1.0) -> Color:
	match palette:
		"red_green":
			return Color(0.28, 0.72, 0.96, alpha)
		"blue_yellow":
			return Color(0.0, 0.78, 0.58, alpha)
		_:
			return Color(0.32, 0.92, 0.42, alpha)


static func cover_light(alpha := 1.0) -> Color:
	match palette:
		"red_green":
			return Color(0.96, 0.88, 0.24, alpha)
		"blue_yellow":
			return Color(0.96, 0.72, 0.22, alpha)
		_:
			return Color(0.96, 0.82, 0.26, alpha)
