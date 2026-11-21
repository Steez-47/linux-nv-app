# Test fixtures

Wine-prefix-shaped trees (`<game>/pfx/drive_c/users/steamuser/...`) used by the tests; they are
copied into a temp dir before use, so tests never touch real game files.

| Fixture | Source |
|---|---|
| `rdr2/…/Settings/system.xml` | real RDR2 (Proton) file, unmodified |
| `rocketleague/…/TASystemSettings.ini` | real Rocket League (Proton) file, CRLF line endings, unmodified |
| `trackmania/…/Config/Default.json` | real Trackmania file (`"key" : value` spacing), unmodified |
| `farmer/…/options.txt` | real The Farmer Was Replaced `key = value` options file |
| `minimotorways/…/deviceSettings_*.json` | real Mini Motorways file, **UTF-16LE without BOM**; hashes in the name zeroed |
| `unreal/…/GameUserSettings.ini` | synthetic, mirrors the standard UE5 layout (CRLF) |
