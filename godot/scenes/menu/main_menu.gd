extends Control
## Main menu (prompt 027), the start scene of the game.
##
## Screens: main (single player, LAN, settings, quit), single-player setup
## (map, biome, own and enemy faction) and settings; "Map editor" opens
## `editor/map_editor.tscn` (prompt 028). A started match is
## handed to `main.tscn` through `match_setup.gd`; LAN opens
## `lan/lan_lobby.tscn`, "Online (Steam)" `online/steam_lobby.tscn`
## (prompt 026), also right away when Steam started the game with
## `+connect_lobby <code>` to join a friend. "Load game" and "Replays" list
## saved games and replays (prompt 038, `files_screen.gd`). "Units" opens
## the unit reference (prompt 066, `units_screen.gd`).
##
## Direct starts skip the menu: `-- --skip-menu` and the arguments that used
## to start the match right away (`--map=…`, `--scenario=…`, `--battle=…`, `--biome=…`, `--trailer=…`,
## `--camera-shots`, `--path-debug`, the benchmarks) go straight to
## `main.tscn`. `-- --self-test` plays the whole flow
## (`menu/flow_self_test.gd`).

const Settings := preload("res://scenes/menu/settings.gd")
const MatchSetup := preload("res://scenes/menu/match_setup.gd")
const MenuTheme := preload("res://scenes/menu/menu_theme.gd")
const SettingsPanel := preload("res://scenes/menu/settings_panel.gd")
const DialogFrame := preload("res://scenes/menu/dialog_frame.gd")
## Width of one column of the main menu's entries.
const MAIN_COLUMN := 360.0
const CreditsPanel := preload("res://scenes/menu/credits_panel.gd")
const FlowSelfTest := preload("res://scenes/menu/flow_self_test.gd")
const SlotList := preload("res://scenes/menu/slot_list.gd")
## Map field, picker and preview (prompt 201).
const MapButton := preload("res://scenes/menu/map_button.gd")
const MapPreview := preload("res://scenes/menu/map_preview.gd")
## Form width of the single-player setup and the room the preview beside
## it needs at least (narrower windows show only the form).
const SETUP_WIDTH := 560.0
const SETUP_PREVIEW_MIN := 380.0
const Music := preload("res://scenes/audio/music.gd")
const LAN_SCENE := "res://scenes/lan/lan_lobby.tscn"
const ONLINE_SCENE := "res://scenes/online/steam_lobby.tscn"
const EDITOR_SCENE := "res://scenes/editor/map_editor.tscn"
## Sound gallery (prompt 029): `-- --sound-gallery` / `--sound-gallery-once`.
const SOUND_GALLERY_SCENE := "res://scenes/tools/sound_gallery.tscn"
const EditorSelfTest := preload("res://scenes/editor/editor_self_test.gd")
const FilesScreen := preload("res://scenes/menu/files_screen.gd")
## Tutorial and missions (prompt 039).
const MissionsScreen := preload("res://scenes/menu/missions_screen.gd")
## Campaigns (prompt 189).
const CampaignScreen := preload("res://scenes/menu/campaign_screen.gd")
const Missions := preload("res://scenes/menu/missions.gd")
## Unit reference (prompt 066).
const UnitsScreen := preload("res://scenes/menu/units_screen.gd")
const DIRECT_FLAGS: Array[String] = [
	"--skip-menu", "--camera-shots", "--path-debug",
	"--terrain-bench", "--terrain-shots", "--objects-bench", "--objects-shots",
]
const DIRECT_PREFIXES: Array[String] = ["--map=", "--scenario=", "--battle=", "--biome=", "--effects-", "--trailer="]
## Biome ids with the translation keys of their names.
const BIOMES: Dictionary[String, String] = {
	"": "MENU_BIOME_MAP", "forest": "MENU_BIOME_FOREST", "desert": "COMMON_BIOME_DESERT",
	"winter": "COMMON_BIOME_WINTER", "mediterranean": "COMMON_BIOME_MEDITERRANEAN",
}

## Screens, by name: "main", "skirmish", "settings", "credits", "load",
## "replays", "missions", "campaign", "units".
var screens: Dictionary[String, Control] = {}
var single_player_button: Button
var lan_button: Button
var online_button: Button
var editor_button: Button
var settings_button: Button
var credits_button: Button
var quit_button: Button
## Saved games and replays (prompt 038).
var load_button: Button
var replays_button: Button
## Tutorial and missions (prompt 039).
var tutorial_button: Button
var missions_button: Button
var missions_screen: MissionsScreen
## Campaigns (prompt 189).
var campaign_button: Button
var campaign_screen: CampaignScreen
## Unit reference (prompt 066).
var units_button: Button
var units_screen: UnitsScreen
## The map: a button that opens the map picker (prompt 201).
var map_button: MapButton
## Preview of the chosen map beside the form (prompt 201).
var map_preview: MapPreview
var _preview_panel: PanelContainer
var _preview_title: Label
var biome_option: OptionButton
## Weather and time of day (prompt 040).
var weather_option: OptionButton
## Start layout of the map (prompt 182), entries of `MatchSetup.variant_choices`.
var variant_option: OptionButton
var _variants: Array[Dictionary] = []
var daytime_option: OptionButton
var faction_option: OptionButton
var enemy_option: OptionButton
var opponent_option: OptionButton
var mode_option: OptionButton
## Teams (prompt 037): 1 vs 1 (the options above), 2 vs 2 or 3 vs 3 with
## computer allies and enemies in `slot_list`.
var players_option: OptionButton
var shared_vision_box: CheckBox
var slot_list: SlotList
var start_button: Button
var settings_panel: PanelContainer
var credits_panel: PanelContainer

## `+connect_lobby` is followed once per process, not on every menu visit.
static var _launch_handled := false
## A direct start (`--battle=…`, `--map=…`, ...) is followed once per process:
## "Main menu" after such a match shows the menu instead of starting it again.
static var _direct_start_handled := false
var _map_info: Label


func _ready() -> void:
	if not _direct_start_handled and _is_direct_start():
		_direct_start_handled = true
		get_tree().change_scene_to_file.call_deferred(MatchSetup.MAIN_SCENE)
		return
	if Array(OS.get_cmdline_user_args()).any(func(arg: String) -> bool: return arg.begins_with("--sound-gallery")):
		get_tree().change_scene_to_file.call_deferred(SOUND_GALLERY_SCENE)
		return
	Settings.ensure_loaded()
	Music.play("menu")
	theme = MenuTheme.get_theme()
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	add_child(MenuTheme.background())
	screens["main"] = _main_screen()
	screens["skirmish"] = _skirmish_screen()
	screens["settings"] = _settings_screen()
	screens["credits"] = _credits_screen()
	for kind in ["load", "replays"]:
		var files := FilesScreen.new()
		files.kind = kind
		files.visible = false
		files.back_pressed.connect(func() -> void: show_screen("main"))
		add_child(files)
		screens[kind] = files
	missions_screen = MissionsScreen.new()
	missions_screen.visible = false
	missions_screen.back_pressed.connect(func() -> void: show_screen("main"))
	add_child(missions_screen)
	screens["missions"] = missions_screen
	campaign_screen = CampaignScreen.new()
	campaign_screen.visible = false
	campaign_screen.back_pressed.connect(func() -> void: show_screen("main"))
	add_child(campaign_screen)
	screens["campaign"] = campaign_screen
	units_screen = UnitsScreen.new()
	units_screen.visible = false
	units_screen.back_pressed.connect(func() -> void: show_screen("main"))
	add_child(units_screen)
	screens["units"] = units_screen
	show_screen("main")
	# Steam starts the game like this when the player joins a friend.
	if SteamLobby.launch_lobby_code() != "" and not _launch_handled:
		_launch_handled = true
		open_online.call_deferred()
		return
	if "--self-test" in OS.get_cmdline_user_args() and MatchSetup.flow_test == null:
		var test := FlowSelfTest.new()
		test.name = "FlowSelfTest"
		MatchSetup.flow_test = test
		# On the root, so it survives the scene changes it drives.
		get_tree().root.add_child.call_deferred(test)
	# Screenshots of menus and HUD (prompt 043, `just l10n-shots`).
	if Array(OS.get_cmdline_user_args()).any(func(a: String) -> bool: return a.begins_with("--l10n-shots=")) \
			and not get_tree().root.has_node("L10nShots"):
		var shots: Node = load("res://scenes/tools/l10n_shots.gd").new()
		shots.name = "L10nShots"
		get_tree().root.add_child.call_deferred(shots)
	# Screenshots of the unit values (prompt 066, `just unit-card-shots`).
	if Array(OS.get_cmdline_user_args()).any(func(a: String) -> bool: return a.begins_with("--unit-card-shots=")) \
			and not get_tree().root.has_node("UnitCardShots"):
		var card_shots: Node = load("res://scenes/tools/unit_card_shots.gd").new()
		card_shots.name = "UnitCardShots"
		get_tree().root.add_child.call_deferred(card_shots)
	# Screenshots of the map picker (prompt 201, `just map-picker-shots`).
	if Array(OS.get_cmdline_user_args()).any(func(a: String) -> bool: return a.begins_with("--map-picker-shots=")) \
			and not get_tree().root.has_node("MapPickerShots"):
		var picker_shots: Node = load("res://scenes/tools/map_picker_shots.gd").new()
		picker_shots.name = "MapPickerShots"
		get_tree().root.add_child.call_deferred(picker_shots)
	# Map editor self-test (prompt 028, `just editor-selftest`).
	if "--editor-self-test" in OS.get_cmdline_user_args() and not get_tree().root.has_node("EditorSelfTest"):
		var editor_test := EditorSelfTest.new()
		editor_test.name = "EditorSelfTest"
		get_tree().root.add_child.call_deferred(editor_test)


## Texts built at run time follow a language change (prompt 043).
func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSLATION_CHANGED and _map_info != null and slot_list != null:
		_update_map_info()
		_update_team_sizes()


func show_screen(screen_name: String) -> void:
	for key in screens:
		screens[key].visible = key == screen_name


## Starts the match chosen on the setup screen.
func start_skirmish() -> void:
	var own: String = MatchSetup.FACTIONS.keys()[faction_option.selected]
	var enemy: String = MatchSetup.FACTIONS.keys()[enemy_option.selected]
	MatchSetup.pending = {
		"map": map_button.map_name,
		"biome": BIOMES.keys()[biome_option.selected],
		"weather": MatchSetup.WEATHERS.keys()[weather_option.selected],
		"daytime": MatchSetup.DAYTIMES.keys()[daytime_option.selected],
		"factions": PackedStringArray([own, enemy]),
		"ai": MatchSetup.OPPONENTS.keys()[opponent_option.selected],
		"mode": MatchSetup.MODES.keys()[mode_option.selected],
		"variant": MatchSetup.resolve_variant(map_button.map_name, selected_variant()),
	}
	if team_size() > 1:
		MatchSetup.pending["slots"] = slot_list.slots()
		MatchSetup.pending["shared_vision"] = shared_vision_box.button_pressed
	print("Menu: starting %s" % MatchSetup.pending)
	get_tree().change_scene_to_file(MatchSetup.MAIN_SCENE)


## Starts the tutorial (prompt 039): the first chapter not won yet
## (prompt 180); the missions screen picks any chapter.
func start_tutorial() -> void:
	var tutorial := Missions.next_chapter()
	if tutorial.is_empty():
		push_error("tutorial mission not found")
		return
	Missions.start(get_tree(), tutorial)


func open_lan() -> void:
	get_tree().change_scene_to_file(LAN_SCENE)


## Opens the online lobby over Steam (prompt 026).
func open_online() -> void:
	get_tree().change_scene_to_file(ONLINE_SCENE)


## Opens the map editor (prompt 028).
func open_editor() -> void:
	get_tree().change_scene_to_file(EDITOR_SCENE)


func _is_direct_start() -> bool:
	for arg in OS.get_cmdline_user_args():
		if arg in DIRECT_FLAGS:
			return true
		for prefix in DIRECT_PREFIXES:
			if arg.begins_with(prefix):
				return true
	return false


func _main_screen() -> Control:
	var box := _centered_column(MAIN_COLUMN)
	box.add_child(MenuTheme.title("MUD AND STEEL"))  # l10n-ignore (game name)
	var subtitle := MenuTheme.hint("MENU_SUBTITLE")
	subtitle.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(subtitle)
	box.add_child(_spacer(4))
	# The entries in one column, or two on a low window (`_fit_main_buttons`).
	var grid := GridContainer.new()
	grid.name = "MainButtons"
	grid.add_theme_constant_override(&"h_separation", 8)
	grid.add_theme_constant_override(&"v_separation", 8)
	box.add_child(grid)
	tutorial_button = _button(grid, "MENU_TUTORIAL", start_tutorial)
	campaign_button = _button(grid, "MENU_CAMPAIGN", func() -> void: show_screen("campaign"))
	missions_button = _button(grid, "MENU_MISSIONS", func() -> void: show_screen("missions"))
	single_player_button = _button(grid, "MENU_SINGLE_PLAYER", func() -> void: show_screen("skirmish"))
	load_button = _button(grid, "MENU_LOAD_GAME", func() -> void: show_screen("load"))
	replays_button = _button(grid, "MENU_REPLAYS", func() -> void: show_screen("replays"))
	lan_button = _button(grid, "MENU_LAN_GAME", open_lan)
	online_button = _button(grid, "MENU_ONLINE", open_online)
	editor_button = _button(grid, "MENU_MAP_EDITOR", open_editor)
	units_button = _button(grid, "MENU_UNITS", func() -> void: show_screen("units"))
	settings_button = _button(grid, "COMMON_SETTINGS", func() -> void: show_screen("settings"))
	credits_button = _button(grid, "MENU_CREDITS", func() -> void: show_screen("credits"))
	quit_button = _button(grid, "COMMON_QUIT", func() -> void: get_tree().quit())
	for button in grid.get_children():
		(button as Control).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	box.add_theme_constant_override(&"separation", 8)
	var frame: Control = box.get_meta(&"screen")
	frame.resized.connect(_fit_main_buttons.bind(box, grid), CONNECT_DEFERRED)
	_fit_main_buttons(box, grid)
	single_player_button.grab_focus.call_deferred()
	# Prompt 044: a crash report of the last session, kept locally.
	if not CrashGuard.last_report.is_empty():
		var crash := MenuTheme.hint(tr("CRASH_LAST_SESSION") % CrashGuard.last_report)
		crash.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		box.add_child(crash)
	return box.get_meta(&"screen")


func _skirmish_screen() -> Control:
	var box := _centered_column(SETUP_WIDTH, true)
	box.add_child(MenuTheme.title("MENU_SINGLE_PLAYER", MenuTheme.HEADING_SIZE))
	# The form on the right, the preview of the map in the room on the left
	# (prompt 201).
	var frame: Control = box.get_meta(&"screen")
	var screen := Control.new()
	screen.name = "SkirmishScreen"
	screen.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	screen.mouse_filter = Control.MOUSE_FILTER_IGNORE
	remove_child(frame)
	screen.add_child(frame)
	add_child(screen)
	_preview_panel = PanelContainer.new()
	screen.add_child(_preview_panel)
	var preview_box := VBoxContainer.new()
	_preview_panel.add_child(preview_box)
	_preview_title = MenuTheme.title("", MenuTheme.HEADING_SIZE)
	preview_box.add_child(_preview_title)
	map_preview = MapPreview.new()
	map_preview.size_flags_vertical = Control.SIZE_EXPAND_FILL
	preview_box.add_child(map_preview)
	screen.resized.connect(_layout_skirmish.bind(screen, frame))
	screen.visibility_changed.connect(_layout_skirmish.bind(screen, frame))
	_layout_skirmish.call_deferred(screen, frame)

	map_button = MapButton.new()
	map_button.picker_parent = self
	var maps := MatchSetup.available_maps()
	map_button.set_map(maps[MatchSetup.default_map_index(maps)])
	map_button.map_changed.connect(func(_name: String) -> void:
		_update_map_info()
		_update_variants()
		_update_team_sizes())
	box.add_child(_row("MATCH_MAP", map_button))
	variant_option = OptionButton.new()
	variant_option.item_selected.connect(func(_index: int) -> void: _update_preview())
	box.add_child(_row("MATCH_VARIANT", variant_option))
	_map_info = MenuTheme.hint("")
	box.add_child(_map_info)

	biome_option = OptionButton.new()
	for id in BIOMES:
		biome_option.add_item(BIOMES[id])
	box.add_child(_row("MATCH_SEASON", biome_option))
	weather_option = OptionButton.new()
	for id in MatchSetup.WEATHERS:
		weather_option.add_item(MatchSetup.WEATHERS[id])
	box.add_child(_row("MATCH_WEATHER", weather_option))
	daytime_option = OptionButton.new()
	for id in MatchSetup.DAYTIMES:
		daytime_option.add_item(MatchSetup.DAYTIMES[id])
	box.add_child(_row("MATCH_DAYTIME", daytime_option))

	faction_option = OptionButton.new()
	enemy_option = OptionButton.new()
	for id in MatchSetup.FACTIONS:
		faction_option.add_item(MatchSetup.FACTIONS[id])
		enemy_option.add_item(MatchSetup.FACTIONS[id])
	faction_option.select(0)
	enemy_option.select(1)
	box.add_child(_row("MATCH_YOUR_SIDE", faction_option))
	box.add_child(_row("MATCH_ENEMY", enemy_option))
	opponent_option = OptionButton.new()
	for id in MatchSetup.OPPONENTS:
		opponent_option.add_item(MatchSetup.OPPONENTS[id])
	opponent_option.select(MatchSetup.OPPONENTS.keys().find(MatchSetup.DEFAULT_OPPONENT))
	box.add_child(_row("MATCH_OPPONENT", opponent_option))
	players_option = OptionButton.new()
	box.add_child(_row("MATCH_PLAYERS", players_option))
	shared_vision_box = CheckBox.new()
	shared_vision_box.text = "MATCH_SHARED_VISION"
	shared_vision_box.button_pressed = true
	box.add_child(shared_vision_box)
	slot_list = SlotList.new()
	slot_list.side_changed.connect(_on_slot_side)
	slot_list.kind_changed.connect(_on_slot_kind)
	box.add_child(slot_list)
	for option in [faction_option, enemy_option, opponent_option, players_option]:
		(option as OptionButton).item_selected.connect(func(_index: int) -> void: _build_slots())
	mode_option = OptionButton.new()
	for id in MatchSetup.MODES:
		mode_option.add_item(MatchSetup.MODES[id])
	mode_option.select(MatchSetup.MODES.keys().find(MatchSetup.DEFAULT_MODE))
	box.add_child(_row("MATCH_MODE", mode_option))
	box.add_child(MenuTheme.hint("MATCH_MODE_HINT"))

	var buttons := HBoxContainer.new()
	buttons.alignment = BoxContainer.ALIGNMENT_END
	box.add_child(buttons)
	_button(buttons, "COMMON_BACK", func() -> void: show_screen("main"))
	start_button = _button(buttons, "COMMON_START", start_skirmish)
	_update_map_info()
	_update_variants()
	_update_team_sizes()
	return screen


## Chooses `map_name` as the picker does (self-tests, tools); false if it
## is not offered.
func select_map(map_name: String) -> bool:
	if not MatchSetup.available_maps().has(map_name):
		return false
	map_button.set_map(map_name)
	return true


## Opens the map picker of the setup screen (prompt 201).
func open_map_picker() -> Control:
	map_button.open_picker()
	return map_button.picker


## Form on the right, preview on the left where there is room; a narrow
## window shows only the form, centered.
func _layout_skirmish(screen: Control, frame: Control) -> void:
	var margin := roundf(clampf(screen.size.y * 0.04, 12.0, 48.0))
	var form_room := maxf(SETUP_WIDTH + 60.0 + 2.0 * margin, screen.size.x * 0.46)
	var wide := screen.size.x - form_room - margin >= SETUP_PREVIEW_MIN
	_preview_panel.visible = wide
	frame.offset_left = screen.size.x - form_room if wide else 0.0
	if wide:
		_preview_panel.position = Vector2(margin, margin)
		_preview_panel.size = Vector2(screen.size.x - form_room - margin, screen.size.y - 2.0 * margin)


## The preview beside the form: the chosen map with the starts of the
## chosen start layout (the standard one for "random").
func _update_preview() -> void:
	if map_preview == null:
		return
	_preview_title.text = MatchSetup.map_title(map_button.map_name)
	map_preview.show_map(map_button.map_name, selected_variant())


## Players per team chosen (1 = one against one).
func team_size() -> int:
	return players_option.selected + 1 if players_option.selected >= 0 else 1


## The sizes the map's start positions allow (prompt 037).
func _update_team_sizes() -> void:
	var starts := MatchSetup.map_starts(map_button.map_name).size()
	var keep := players_option.selected
	players_option.clear()
	for n in range(1, maxi(starts / 2, 1) + 1):
		players_option.add_item(tr("MATCH_TEAM_SIZE") % [n, n])
	players_option.select(clampi(keep, 0, players_option.item_count - 1))
	_build_slots()


## Slots for the chosen size: you in slot 0, computers of the opponent's
## level everywhere else, teams as the map suggests, your faction for
## your team and the enemy's for the other.
func _build_slots() -> void:
	var size := team_size()
	slot_list.visible = size > 1
	shared_vision_box.visible = size > 1
	if size <= 1:
		return
	var own: String = MatchSetup.FACTIONS.keys()[faction_option.selected]
	var enemy: String = MatchSetup.FACTIONS.keys()[enemy_option.selected]
	var level: String = MatchSetup.OPPONENTS.keys()[opponent_option.selected]
	var starts := MatchSetup.map_starts(map_button.map_name)
	var own_team: int = starts[0]["team"]
	var slots: Array = []
	for s in starts.slice(0, size * 2):
		var i: int = s["player"]
		var team: int = s["team"]
		slots.append({
			"index": i, "kind": "human" if i == 0 else "computer", "level": level,
			"team": team, "faction": own if team == own_team else enemy,
			"name": tr("MATCH_YOU") if i == 0 else "", "local": i == 0, "ready": false,
		})
	slot_list.show_slots(slots)


func _on_slot_kind(index: int, kind: String, level: String) -> void:
	var slots := slot_list.slots()
	slots[index]["kind"] = kind
	slots[index]["level"] = level
	slot_list.show_slots(slots)


func _on_slot_side(index: int, team: int, faction: String) -> void:
	var slots := slot_list.slots()
	slots[index]["team"] = team
	slots[index]["faction"] = faction
	slot_list.show_slots(slots)


func _settings_screen() -> Control:
	var center := DialogFrame.new(true)
	add_child(center)
	settings_panel = SettingsPanel.new()
	settings_panel.closed.connect(func() -> void: show_screen("main"))
	center.add_child(settings_panel)
	return center


## Credits and licenses (prompt 044).
func _credits_screen() -> Control:
	var center := DialogFrame.new(true)
	add_child(center)
	credits_panel = CreditsPanel.new()
	credits_panel.closed.connect(func() -> void: show_screen("main"))
	center.add_child(credits_panel)
	return center


## Layout of the main menu's entries for the window (prompt 066: twelve
## entries fit 720 pixels): one column of 40 px buttons where there is
## room, flatter (down to 32 px) when the window is a little low, two
## columns when it is lower still; the column scrolls only after that.
func _fit_main_buttons(box: VBoxContainer, grid: GridContainer) -> void:
	var frame: Control = box.get_meta(&"screen")
	if frame.size.y <= 0.0:
		return
	var room: float = frame.size.y - 2.0 * frame.call("margin")
	for columns in [1, 2]:
		grid.columns = columns
		box.custom_minimum_size.x = MAIN_COLUMN * columns + 8.0 * (columns - 1)
		var rows := ceili(float(grid.get_child_count()) / columns)
		_main_button_height(grid, 40.0)
		var spare := room - box.get_combined_minimum_size().y
		_main_button_height(grid, clampf(floorf(40.0 + spare / rows), 32.0, 40.0))
		if room - box.get_combined_minimum_size().y >= 0.0:
			return


func _main_button_height(grid: GridContainer, height: float) -> void:
	for button in grid.get_children():
		(button as Control).custom_minimum_size.y = height


## The start layout chosen (`standard`, `random` or a variant name).
func selected_variant() -> String:
	if _variants.is_empty() or variant_option.selected < 0:
		return "standard"
	return _variants[variant_option.selected]["name"]


## Fills the start layouts of the chosen map (prompt 182).
func _update_variants() -> void:
	_variants = MatchSetup.variant_choices(map_button.map_name)
	variant_option.clear()
	for v in _variants:
		variant_option.add_item(v["label"])
	variant_option.select(0)
	variant_option.disabled = _variants.size() <= 1
	_update_preview()


func _update_map_info() -> void:
	var map_name := map_button.map_name
	var info := MatchSetup.describe_map(map_name)
	if map_name == MatchSetup.BUILTIN_MAP:
		info = tr("MATCH_BUILTIN_MAP") + " " + info
	if MatchSetup.is_large(map_name):
		info += ". " + tr("MATCH_LARGE_MAP")
	_map_info.text = info


## A centered column, as high as it needs and scrolling on a small window
## (`dialog_frame.gd`); the screen root is stored as meta "screen".
func _centered_column(width: float, panel := false) -> VBoxContainer:
	var center := DialogFrame.new(false)
	add_child(center)
	var box := VBoxContainer.new()
	box.custom_minimum_size = Vector2(width, 0)
	if panel:
		var frame := PanelContainer.new()
		center.add_child(frame)
		center.scroll_in(frame, box)
	else:
		var holder := MarginContainer.new()
		center.add_child(holder)
		center.scroll_in(holder, box)
	box.set_meta(&"screen", center)
	return box


func _button(parent: Control, text: String, action: Callable) -> Button:
	var button := Button.new()
	button.text = text
	button.custom_minimum_size = Vector2(140, 44)
	button.pressed.connect(action)
	parent.add_child(button)
	return button


func _row(text: String, control: Control) -> Control:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.custom_minimum_size = Vector2(170, 0)
	row.add_child(label)
	control.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(control)
	return row


func _spacer(height: float) -> Control:
	var spacer := Control.new()
	spacer.custom_minimum_size = Vector2(0, height)
	return spacer
