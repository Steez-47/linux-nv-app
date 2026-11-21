# Curated game descriptors

One JSON file per game (or engine) — embedded with `include_str!` in `known.rs` (add new files to
`SOURCES` there). A descriptor never *creates* keys unless a control sets `"create": true`
(INI/CFG only); a wrong key just makes the control show as unavailable.

```jsonc
{
  "id": "rdr2",                       // control ids become game.<id>.<control id>
  "name": "...", "confidence": "verified | high | medium", "notes": "...",
  "match": { "appIds": ["1174180"], "nameRegex": "^red dead redemption 2$", "anyFile": ["prefix:AppData/Local/*/Saved/..."] },
  "files": { "system": { "format": "xml", "locations": ["prefix:Documents/.../system.xml"] } },
  "controls": [{
    "id": "vsync", "label": "V-Sync", "group": "Display", "default": true, "advanced": false,
    "kind": { "type": "toggle", "trueRaw": "1", "falseRaw": "0" },
    //  | { "type": "slider", "min": 0, "max": 360, "step": 1, "unit": "fps", "decimals": 6, "scale": 1 }
    //  | { "type": "select", "options": [{ "value": "high", "label": "High", "raw": "kSettingLevel_High" }] }
    //  | { "type": "text" }
    "targets": [{ "file": "system", "section": "video", "key": "vSync" }],  // 2 targets = "WxH" composite (join, default "x")
    "also": []                         // extra keys written with the same value (never read, skipped if absent)
  }],
  "presets": [{ "name": "low", "values": { "vsync": false } }]
}
```

* Locations are `root:relative/glob` — roots: `prefix` (Wine user dir), `install`, `home`, `config`,
  `data`, `steam`; `*`/`?` globs, case-insensitive, `{appid}`/`{name}` variables. The first location
  with an existing file wins (newest file within it).
* `section` may be `re:<regex>` (e.g. Unreal's `/Script/<Game>.GameUserSettings`); all matching
  sections containing the key are written.
* Section/key naming for each file format is documented in `formats/mod.rs`.
