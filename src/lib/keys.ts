// Converts browser key events into the names Minecraft stores in options.txt.

const special: Record<string, string> = {
  Space: "space", Tab: "tab", Enter: "enter", Escape: "escape", Backspace: "backspace",
  Backquote: "grave.accent", Minus: "minus", Equal: "equal",
  BracketLeft: "left.bracket", BracketRight: "right.bracket", Semicolon: "semicolon",
  Quote: "apostrophe", Comma: "comma", Period: "period", Slash: "slash", Backslash: "backslash",
  ShiftLeft: "left.shift", ShiftRight: "right.shift", ControlLeft: "left.control", ControlRight: "right.control",
  AltLeft: "left.alt", AltRight: "right.alt", ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right",
  Insert: "insert", Delete: "delete", Home: "home", End: "end", PageUp: "page.up", PageDown: "page.down",
  CapsLock: "caps.lock", NumpadEnter: "keypad.enter", NumpadAdd: "keypad.add", NumpadSubtract: "keypad.subtract",
  NumpadMultiply: "keypad.multiply", NumpadDivide: "keypad.divide", NumpadDecimal: "keypad.decimal",
};

export function codeToKey(code: string): string | null {
  if (special[code]) return "key.keyboard." + special[code];
  let m = /^Key([A-Z])$/.exec(code);
  if (m) return "key.keyboard." + m[1].toLowerCase();
  m = /^Digit(\d)$/.exec(code);
  if (m) return "key.keyboard." + m[1];
  m = /^F(\d{1,2})$/.exec(code);
  if (m && +m[1] >= 1 && +m[1] <= 25) return "key.keyboard.f" + m[1];
  m = /^Numpad(\d)$/.exec(code);
  if (m) return "key.keyboard.keypad." + m[1];
  return null;
}

export function mouseToKey(button: number): string {
  return button === 0 ? "key.mouse.left" : button === 1 ? "key.mouse.middle" : button === 2 ? "key.mouse.right" : `key.mouse.${button + 1}`;
}

export function keyLabel(k: string): string {
  if (k.endsWith(".unknown")) return "Not bound";
  const mouse = k.startsWith("key.mouse.");
  const name = k.replace(/^key\.(keyboard|mouse)\./, "");
  const pretty = name.split(".").map((w) => (w.length === 1 ? w.toUpperCase() : w[0].toUpperCase() + w.slice(1))).join(" ");
  return mouse ? `Mouse ${pretty}` : pretty;
}
