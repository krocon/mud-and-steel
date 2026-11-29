extends GridContainer
## The players of a match as a table (prompt 143: up to twelve, in up to six
## teams), on the pause menu and the result screen: the player's color with
## its number (colors alone do not survive color vision deficiencies), who
## it is, its team, its units, the resources of the own team (allies only)
## or, on the result screen, units lost and enemies destroyed, and how it
## stands. Grouped by team, the own team first.

const MatchSetup := preload("res://scenes/menu/match_setup.gd")
const RelationColors := preload("res://scenes/hud/relation_colors.gd")
const Language := preload("res://scenes/menu/language.gd")

const SWATCH := Vector2(24, 20)

## Rows shown last (self-test): dictionaries with `id`, `team`, `units`.
var rows: Array[Dictionary] = []


func _init() -> void:
	columns = 6
	add_theme_constant_override("h_separation", 10)
	add_theme_constant_override("v_separation", 2)


## Fills the table from `SimHost.match_players()` and the defeats of
## `match_result`; `final` (the result screen) shows losses and kills of
## `match_stats` instead of the own team's resources.
func show_players(sim_host: SimHost, final := false) -> void:
	for child in get_children():
		remove_child(child)
		child.queue_free()
	rows.clear()
	var me := sim_host.local_player()
	var players: Array = sim_host.match_players()
	var result: Dictionary = sim_host.match_result()
	var stats: Array = sim_host.match_stats() if final else []
	var defeats: Dictionary = {}
	for p: Dictionary in result.get("players", []):
		defeats[int(p["id"])] = p
	var by_id: Dictionary = {}
	for s: Dictionary in stats:
		by_id[int(s["id"])] = s
	var own_team := -1
	for p: Dictionary in players:
		if int(p["id"]) == me:
			own_team = int(p["team"])
	# The own team first, then by team, then by player.
	players.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var ka := [0 if int(a["team"]) == own_team else 1, int(a["team"]), int(a["id"])]
		var kb := [0 if int(b["team"]) == own_team else 1, int(b["team"]), int(b["id"])]
		return ka < kb)
	_header(not final)
	for p: Dictionary in players:
		var id: int = p["id"]
		var team: int = p["team"]
		rows.append({"id": id, "team": team, "units": int(p["units"])})
		add_child(_swatch(id))
		var faction: String = p.get("faction", "")
		var who := tr("COMMON_PLAYER_N") % (id + 1)
		if MatchSetup.FACTIONS.has(faction):
			who += " – " + tr(MatchSetup.FACTIONS[faction])
		if id == me:
			who += " " + tr("MATCH_SUFFIX_YOU")
		_cell(who, id == me)
		_cell(tr("COMMON_TEAM_N") % (team + 1) if team >= 0 else "–")
		_cell(str(p["units"]))
		if not final:
			var account: PackedInt64Array = p.get("account", PackedInt64Array())
			_cell(tr("PLAYERS_ACCOUNT") % [account[0], account[1], account[2]] if account.size() == 3 else "")
		else:
			var s: Dictionary = by_id.get(id, {})
			_cell(tr("PLAYERS_LOSSES") % [int(s.get("lost", 0)), int(s.get("kills", 0))] if not s.is_empty() else "")
		var state := ""
		var standing: Dictionary = defeats.get(id, {})
		if standing.get("defeated", false) or (standing.is_empty() and p["defeated"]):
			state = Language.code_text("RESULT_DEFEAT_", standing.get("reason", "eliminated"))
		_cell(state)


func _header(in_match: bool) -> void:
	for key: String in ["", "PLAYERS_PLAYER", "PLAYERS_TEAM", "PLAYERS_UNITS",
			"PLAYERS_RESOURCES" if in_match else "PLAYERS_LOST_KILLS", ""]:
		var label := _cell(tr(key) if not key.is_empty() else "")
		label.modulate = Color(1, 1, 1, 0.65)


func _swatch(id: int) -> Control:
	var swatch := ColorRect.new()
	swatch.custom_minimum_size = SWATCH
	swatch.color = RelationColors.player_color(id)
	var number := Label.new()
	number.text = str(id + 1)
	number.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	number.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	number.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	number.add_theme_color_override("font_color", RelationColors.text_on(swatch.color))
	swatch.add_child(number)
	return swatch


func _cell(text: String, strong := false) -> Label:
	var label := Label.new()
	label.text = text
	if strong:
		label.add_theme_color_override("font_color", Color(1.0, 0.95, 0.75))
	add_child(label)
	return label
