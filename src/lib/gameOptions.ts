// Schema of the game's options. Values are stored exactly as options.txt writes them.
// Unknown or changed keys are harmless: the game skips values it does not understand.

export type Def =
  | { kind: "toggle"; key: string; label: string; def: string; on: string; off: string; hint?: string }
  | { kind: "slider"; key: string; label: string; def: string; min: number; max: number; step: number; show: (n: number) => string; from?: (s: string) => number; to?: (n: number) => string; int?: boolean; hint?: string }
  | { kind: "select"; key: string; label: string; def: string; options: [string, string][]; hint?: string }
  | { kind: "key"; key: string; label: string; def: string };

const T = (key: string, label: string, def: boolean, o: { on?: string; off?: string; hint?: string } = {}): Def => {
  const on = o.on ?? "true", off = o.off ?? "false";
  return { kind: "toggle", key, label, def: def ? on : off, on, off, hint: o.hint };
};
const S = (key: string, label: string, min: number, max: number, step: number, def: string, show: (n: number) => string,
  o: { int?: boolean; from?: (s: string) => number; to?: (n: number) => string; hint?: string } = {}): Def =>
  ({ kind: "slider", key, label, def, min, max, step, show, ...o });
const L = (key: string, label: string, def: string, options: [string, string][], hint?: string): Def =>
  ({ kind: "select", key, label, def, options, hint });
const K = (key: string, label: string, def: string): Def => ({ kind: "key", key, label, def });

const pct = (n: number) => `${Math.round(n * 100)}%`;
const vol = (key: string, label: string) => S(key, label, 0, 1, 0.01, "1.0", pct);

export interface Category { id: string; label: string; items: Def[] }

export const CATEGORIES: Category[] = [
  {
    id: "video", label: "Video", items: [
      S("fov", "Field of view", 30, 110, 1, "0.0", (n) => (n === 70 ? "Normal" : `${n}`), {
        from: (s) => Math.round(Number(s) * 40 + 70),
        to: (n) => String(Math.round(((n - 70) / 40) * 1000) / 1000),
      }),
      S("renderDistance", "Render distance", 2, 32, 1, "12", (n) => `${n} chunks`, { int: true }),
      S("simulationDistance", "Simulation distance", 5, 32, 1, "12", (n) => `${n} chunks`, { int: true }),
      S("maxFps", "Max framerate", 10, 260, 10, "120", (n) => (n >= 260 ? "Unlimited" : `${n} fps`), { int: true }),
      T("enableVsync", "VSync", true),
      L("graphicsMode", "Graphics", "1", [["0", "Fast"], ["1", "Fancy"], ["2", "Fabulous"]]),
      L("guiScale", "GUI scale", "0", [["0", "Auto"], ["1", "1"], ["2", "2"], ["3", "3"], ["4", "4"]]),
      L("renderClouds", "Clouds", '"true"', [['"true"', "Fancy"], ['"fast"', "Fast"], ['"false"', "Off"]]),
      L("particles", "Particles", "0", [["0", "All"], ["1", "Decreased"], ["2", "Minimal"]]),
      T("ao", "Smooth lighting", true),
      S("biomeBlendRadius", "Biome blend", 0, 7, 1, "2", (n) => `${2 * n + 1}×${2 * n + 1}`, { int: true }),
      S("mipmapLevels", "Mipmap levels", 0, 4, 1, "4", (n) => (n === 0 ? "Off" : `${n}`), { int: true }),
      S("entityDistanceScaling", "Entity distance", 0.5, 5, 0.25, "1.0", pct),
      T("entityShadows", "Entity shadows", true),
      S("gamma", "Brightness", 0, 1, 0.05, "0.5", (n) => (n === 0 ? "Moody" : n === 1 ? "Bright" : pct(n))),
      S("screenEffectScale", "Distortion effects", 0, 1, 0.05, "1.0", pct),
      S("fovEffectScale", "FOV effects", 0, 1, 0.05, "1.0", pct),
      S("darknessEffectScale", "Darkness pulsing", 0, 1, 0.05, "1.0", pct),
      S("damageTiltStrength", "Damage tilt", 0, 1, 0.05, "1.0", pct),
      S("glintSpeed", "Glint speed", 0, 1, 0.05, "0.5", pct),
      S("glintStrength", "Glint strength", 0, 1, 0.05, "0.75", pct),
      S("menuBackgroundBlurriness", "Menu background blur", 0, 10, 1, "5", (n) => `${n}`, { int: true }),
      T("bobView", "View bobbing", true),
      L("attackIndicator", "Attack indicator", "1", [["0", "Off"], ["1", "Crosshair"], ["2", "Hotbar"]]),
      L("prioritizeChunkUpdates", "Chunk builder", "0", [["0", "Threaded"], ["1", "Semi blocking"], ["2", "Fully blocking"]]),
    ],
  },
  {
    id: "sound", label: "Sound", items: [
      vol("soundCategory_master", "Master volume"),
      vol("soundCategory_music", "Music"),
      vol("soundCategory_record", "Jukebox and note blocks"),
      vol("soundCategory_weather", "Weather"),
      vol("soundCategory_block", "Blocks"),
      vol("soundCategory_hostile", "Hostile creatures"),
      vol("soundCategory_neutral", "Friendly creatures"),
      vol("soundCategory_player", "Players"),
      vol("soundCategory_ambient", "Ambient and environment"),
      vol("soundCategory_voice", "Voice and speech"),
      T("showSubtitles", "Show subtitles", false),
      T("directionalAudio", "Directional audio", false),
    ],
  },
  {
    id: "controls", label: "Controls", items: [
      S("mouseSensitivity", "Mouse sensitivity", 0, 1, 0.01, "0.5", (n) => (n === 0 ? "Zzz" : n === 1 ? "HYPERSPEED!!!" : `${Math.round(n * 200)}%`)),
      S("mouseWheelSensitivity", "Scroll sensitivity", 0.1, 10, 0.1, "1.0", (n) => `${n.toFixed(1)}×`),
      T("invertYMouse", "Invert mouse", false),
      T("rawMouseInput", "Raw input", true),
      T("discrete_mouse_scroll", "Discrete scrolling", false),
      T("toggleCrouch", "Toggle sneak", false),
      T("toggleSprint", "Toggle sprint", false),
      T("autoJump", "Auto-jump", false),
      K("key_key.forward", "Walk forwards", "key.keyboard.w"),
      K("key_key.left", "Strafe left", "key.keyboard.a"),
      K("key_key.back", "Walk backwards", "key.keyboard.s"),
      K("key_key.right", "Strafe right", "key.keyboard.d"),
      K("key_key.jump", "Jump", "key.keyboard.space"),
      K("key_key.sneak", "Sneak", "key.keyboard.left.shift"),
      K("key_key.sprint", "Sprint", "key.keyboard.left.control"),
      K("key_key.attack", "Attack / destroy", "key.mouse.left"),
      K("key_key.use", "Use item / place block", "key.mouse.right"),
      K("key_key.pickItem", "Pick block", "key.mouse.middle"),
      K("key_key.inventory", "Open inventory", "key.keyboard.e"),
      K("key_key.swapOffhand", "Swap offhand", "key.keyboard.f"),
      K("key_key.drop", "Drop item", "key.keyboard.q"),
      K("key_key.chat", "Open chat", "key.keyboard.t"),
      K("key_key.command", "Open command", "key.keyboard.slash"),
      K("key_key.playerlist", "List players", "key.keyboard.tab"),
      K("key_key.screenshot", "Take screenshot", "key.keyboard.f2"),
      K("key_key.togglePerspective", "Change perspective", "key.keyboard.f5"),
      K("key_key.fullscreen", "Fullscreen", "key.keyboard.f11"),
      K("key_key.advancements", "Advancements", "key.keyboard.l"),
      K("key_key.hotbar.1", "Hotbar 1", "key.keyboard.1"),
      K("key_key.hotbar.2", "Hotbar 2", "key.keyboard.2"),
      K("key_key.hotbar.3", "Hotbar 3", "key.keyboard.3"),
      K("key_key.hotbar.4", "Hotbar 4", "key.keyboard.4"),
      K("key_key.hotbar.5", "Hotbar 5", "key.keyboard.5"),
      K("key_key.hotbar.6", "Hotbar 6", "key.keyboard.6"),
      K("key_key.hotbar.7", "Hotbar 7", "key.keyboard.7"),
      K("key_key.hotbar.8", "Hotbar 8", "key.keyboard.8"),
      K("key_key.hotbar.9", "Hotbar 9", "key.keyboard.9"),
    ],
  },
  {
    id: "chat", label: "Chat", items: [
      L("chatVisibility", "Chat", "0", [["0", "Shown"], ["1", "Commands only"], ["2", "Hidden"]]),
      T("chatColors", "Colors", true),
      T("chatLinks", "Web links", true),
      T("chatLinksPrompt", "Prompt on links", true),
      T("autoSuggestions", "Command suggestions", true),
      T("hideMatchedNames", "Hide matched names", true),
      T("onlyShowSecureChat", "Only show secure chat", false),
      T("reducedDebugInfo", "Reduced debug info", false),
      S("chatOpacity", "Text opacity", 0, 1, 0.05, "1.0", pct),
      S("textBackgroundOpacity", "Background opacity", 0, 1, 0.05, "0.5", pct),
      S("chatScale", "Chat text size", 0, 1, 0.05, "1.0", pct),
      S("chatLineSpacing", "Line spacing", 0, 1, 0.05, "0.0", pct),
      S("chatWidth", "Chat width", 0, 1, 0.05, "1.0", pct),
      S("chatHeightFocused", "Focused height", 0, 1, 0.05, "1.0", pct),
      S("chatHeightUnfocused", "Unfocused height", 0, 1, 0.05, "0.4375", pct),
      S("chatDelay", "Chat delay", 0, 6, 0.5, "0.0", (n) => (n === 0 ? "None" : `${n.toFixed(1)} s`)),
    ],
  },
  {
    id: "access", label: "Accessibility", items: [
      L("narrator", "Narrator", "0", [["0", "Off"], ["1", "All"], ["2", "Chat"], ["3", "System"]]),
      T("highContrast", "High contrast", false),
      T("hideLightningFlashes", "Hide lightning flashes", false),
      T("darkMojangStudiosBackground", "Dark loading background", false),
      T("advancedItemTooltips", "Advanced tooltips", false),
      T("pauseOnLostFocus", "Pause when window loses focus", true),
      T("showAutosaveIndicator", "Autosave indicator", true),
      T("tutorialStep", "Hints and tutorial", true, { on: "movement", off: "none" }),
      T("skipMultiplayerWarning", "Skip multiplayer warning", false),
      T("realmsNotifications", "Realms notifications", true),
      S("notificationDisplayTime", "Notification time", 0.5, 10, 0.5, "1.0", (n) => `${n.toFixed(1)}×`),
      S("panoramaScrollSpeed", "Menu panorama speed", 0, 1, 0.05, "1.0", pct),
    ],
  },
  {
    id: "skin", label: "Skin & language", items: [
      T("modelPart_cape", "Cape", true),
      T("modelPart_hat", "Hat", true),
      T("modelPart_jacket", "Jacket", true),
      T("modelPart_left_sleeve", "Left sleeve", true),
      T("modelPart_right_sleeve", "Right sleeve", true),
      T("modelPart_left_pants_leg", "Left pants leg", true),
      T("modelPart_right_pants_leg", "Right pants leg", true),
      L("mainHand", "Main hand", '"right"', [['"right"', "Right"], ['"left"', "Left"]]),
      L("lang", "Language", "en_us", [
        ["en_us", "English (US)"], ["en_gb", "English (UK)"], ["it_it", "Italiano"], ["es_es", "Español (España)"],
        ["es_mx", "Español (México)"], ["fr_fr", "Français"], ["de_de", "Deutsch"], ["pt_br", "Português (Brasil)"],
        ["pt_pt", "Português (Portugal)"], ["nl_nl", "Nederlands"], ["pl_pl", "Polski"], ["ru_ru", "Русский"],
        ["tr_tr", "Türkçe"], ["ja_jp", "日本語"], ["ko_kr", "한국어"], ["zh_cn", "简体中文"], ["zh_tw", "繁體中文"],
      ]),
    ],
  },
];
