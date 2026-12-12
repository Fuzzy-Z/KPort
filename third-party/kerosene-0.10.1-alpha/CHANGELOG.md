# Kerosene changelog

Kerosene was called Vice VI up to 0.4.2-alpha; entries before 0.5.0 use the old names.

Versions follow MAJOR.MINOR.PATCH with a tag while in development (`-alpha`, `-beta`). The version lives in
`src/version.h`; bump it and add an entry here for every build you hand out.

## 0.10.1-alpha (2026-12-09)

**Nerr and Vodka, play as or copy any NPC, Saved NPCs, Infinite Fuel and Focus, Criminal Profile, Relationship, six
stars and a working Reveal Map.** The larp zip works on Nerr and on [Vodka](https://github.com/skuza-oss/vodka), skuza's
fork of larp, and `install.bat` finds both. You can take over a person in the street or become a copy of anyone, keep
twenty people with their outfits and star any model's looks, keep your tank and your Focus full, set and lock Jason's
and Lucia's criminal profile and relationship, go to six stars and lock your wanted level, cash and BuckMe, and clear
the map's fog. Add Cash now works from $0. Everything new was checked in game on 1.0.2.1.

Thanks to [woxa99](https://github.com/woxa99) ([#20](https://github.com/ACDevkit/Kerosene/pull/20): Vodka, the NPC
features, Unlimited Focus), [Gamen0ut](https://github.com/Gamen0ut) ([#54](https://github.com/ACDevkit/Kerosene/pull/54)-[#58](https://github.com/ACDevkit/Kerosene/pull/58):
fuel and no key, Irredeemable, Refill Focus, Relationship, six stars and the locks),
[lixiangwuxian](https://github.com/lixiangwuxian) ([#35](https://github.com/ACDevkit/Kerosene/pull/35): Criminal Profile)
and [Kyuhl](https://github.com/Kyuhl) ([#48](https://github.com/ACDevkit/Kerosene/pull/48): Reveal Map). Also fixed: a
freeze, then a crash, under Nerr when a Bluetooth controller disconnected.

Added
- **Nerr support.** The larp zip works on Nerr (Nerr-Windows-x64, 4.0 r5): Nerr keeps larp's layout in its `runtime`
  folder. `install.bat` finds Nerr by itself (searching, the running game, or the Nerr folder dragged onto it, also
  its `runtime` or `runtime\bin` folder) and installs into `runtime`; Kerosene copied by hand into Nerr's own folder,
  where nothing loads it, is moved to the backup. It leaves Nerr's `runtime\mods\Menyoo` alone and warns when Nerr's
  own "Load local DLL and ASI mods" is on. Tested in game: menu, noclip, wardrobe, model change, vehicle spawning.
  `tests\installer\run-tests.cmd` has Nerr cases (N1-N9). The install guide in the larp zip (`INSTALL.txt`) has a NERR
  section (where the files go, Nerr's keys, how to uninstall), and the README, ADDONS and KNOWN-LIMITS cover Nerr.
- **Vodka support** (the Vodka port by woxa99, pull request #20). Kerosene tells Vodka apart by its program,
  `vodka.exe` (or `larp.exe` with `vodka-launcher.exe` beside it, as in Vodka's releases before the rename), and keeps
  off Vodka's own keys: F5 (force on foot), F6 (cursor lock), F7 (first person), F8 (vehicle camera auto-center), F9
  (performance HUD) and F10 (settings menu). The automatic keys there are **F4** for the menu, F3 clean recording, F2
  Ghost Observer, F11 Noclip and F12 First Person. A key saved earlier that Vodka uses goes back to automatic with a
  notification. Before this, Kerosene took Vodka for VIctory and put the menu on F7, Vodka's first-person key, and
  First Person on F5, its on-foot toggle. Menu Settings > Hotkeys names the layer, and First Person says Vodka has its
  own. **The larp zip and its installer:** Vodka has no `bin` folder: it loads `xinput1_4.dll` from beside
  `vodka.exe`. `install.bat` finds Vodka (from the Vodka launcher's settings, a running Vodka, the folder used last
  time or the same search as larp's, all in one pass), puts the zip's `bin\xinput1_4.dll` beside `vodka.exe` and the
  `mods` folder next to it, asks before replacing another mod's `xinput1_4.dll`, saves what it replaces in
  `Kerosene-backup`, and warns when a `mods\ViceHook.dll` one folder up would load instead. When it finds more than
  one of larp, Nerr and Vodka it lists them by name and asks. It never changes Vodka's own files, and Vodka's updater
  leaves Kerosene's alone. `tests\installer\run-tests.cmd` has Vodka cases (K1-K16). The larp zip's `INSTALL.txt` has
  a VODKA section, and the README, the VIctory/darner guide and the addon guide cover Vodka.
  `release/vicehook-vodka-loader.patch`, from the same pull request, is an optional change to ViceHook's loader: it
  already finds `mods\` beside `vodka.exe`, and with the patch it never takes one from the folder above under Vodka.
- **Play as Nearest NPC** (Peds; from woxa99's pull request #20, through the same control switch as the Model Changer). Take over the person
  you face within 10 m (else the nearest) who is on foot and play as them, in their own clothes; **Restore Original Character** brings you
  back, and they stay in the world. Not story characters (taking Lucia while you're Jason would hand the story a ped
  it doesn't expect), the cast of a story scene (only the street's own people: taking the prison prologue's
  inmates crashed the game), your bodyguards, animals (Peds > Animals) or anyone in a vehicle. Your story character is kept
  hidden as for a model change, and comes back by itself if the NPC dies; you can go from one NPC to the next, or to
  any model in the Model Changer. **NPC Inspector > Play As Selected Ped** does the same for the ped you selected.
  Not while you're in a vehicle, during a character switch or with the screen faded out.
  Beyond the pull request: the NPC you leave goes back to the world as it was. God Mode, Invisible and Freeze, which
  the Player page keeps putting on the ped you control, are taken off it again (before, a ped you played as with God
  Mode on stayed invincible), and the game may stream it out again. The pull request's mission and cutscene checks
  are left out: they asked three unnamed natives by guess, and a wrong guess would refuse the switch in free roam (the
  Model Changer has no such check either). The NPC is moved onto the spot you stood on, not 1.5 m beside it (which
  could be inside a wall), unless you were an NPC yourself, who stays there.
- **Copy Nearest NPC** (Peds). Become a copy of the person you face, their model in the clothes they wear, the way
  Saved NPCs' Become Them does; they stay where they are. It works on anyone, the people of a story scene too, who
  can't be taken over. Restore Original Character brings you back.
- **Saved NPCs** (Peds; woxa99's idea from pull request #20). Twenty slots, kept between game sessions in
  `Kerosene\saved_npcs.ini`. **Save Person You're Facing** (within 10 m, else the nearest) and **Save NPC Inspector's
  Ped** at the top save them with their model and exact outfit into the first free slot. Each saved person opens their
  own page: **Spawn Them** (3 m in front of you, dressed as they were), **Become Them** (Restore Original Character
  brings you back), **Replace With** the person you face or the inspector's ped, and **Delete**; Right on them spawns
  them at once. Several can stand around together (Despawn Previous is the Ped Spawner's). The outfit is saved and put
  back by the Wardrobe's outfit code (every piece by its key, as Wardrobe > Outfits does), not the pull request's:
  that kept one outfit hash per NPC, read through an unnamed native, and asked the game's outfit task for it again, so
  an NPC in a mix of pieces (which has no such hash) came back in its model's default clothes. Clothes with no key of
  their own (a model with looks, such as the prison's guards and inmates, `m_int_prolo_f_00` with 72) only come back
  as the look they belong to, and the game doesn't say which look a ped wears. So the first save of such a model
  learns the pieces of each of its looks whose files are in, on a hidden ped under you (a few seconds, once: they're
  kept in `Kerosene\look_items.ini`), and every save picks the look holding the ped's pieces, or the closest one, and
  keeps `look:N`; the slot shows it ("M Int Prolo F 00, look 12"). Looks are never tried on a ped you can see or on
  you, and a second press of Right while a save runs is ignored. A slot saved before this (as the model alone) says to
  save it again.
- **Saved Character Looks** (Peds, EXP; from woxa99's pull request #20). Press **Right** on a look in **Character Looks**
  (any Clothing page, or the Wardrobe while you're a model) to star it; up to 150 starred looks are kept between game
  sessions in `Kerosene\saved_character_looks.ini` (model and look number). In **Peds > Saved Character
  Looks** each one opens its own page: **Spawn in This Look** (3 m in front of you), **Become This Look** or **Remove
  Star**; Right on it spawns it at once. A starred look shows **Starred** on its row.
- **Select Nearest Ped** on the ped Clothing page (Peds > Ped Spawner > Clothing, NPC Inspector > Clothing; from
  woxa99's pull request #20): the page dresses the person you face within 10 m instead, else the nearest within 40 m,
  who becomes the NPC Inspector's ped too.
- **Infinite Fuel, Refuel and No Key Needed** (Vehicle Spawner and Vehicle Options; Gamen0ut, pull request #54; all four checked in game on
  1.0.2.1). A spawned modern car asked for "Clone Key" and wouldn't start until the story gives the Key Cloner (chapter
  3): **Vehicle Spawner > No Key Needed** (on by default) unlocks every car you spawn and clears its immobilizer, as it
  appears and again 1 s and 4 s later, and **Vehicle Options > Unlock (No Key)** does it for the car you're in (lock
  state 1, then 0xE0EF4FFB6A7C23C7 / 0xEF7185CF3B34C7C6 with FALSE, as oakboat/gta6master and VISE do). **Refuel**
  fills the tank (its row shows the fuel left) and **Infinite Fuel** keeps the tank of the car you're in full, on the
  petrol natives from VISE's analysis of 1.0.2.1; the car you leave burns fuel again. Kerosene sets the tank's minimum
  when you change cars and checks it every few seconds, instead of every half second.
- **Unlimited Focus** and **Refill Focus** (Player, beside Unlimited Stamina; Unlimited Focus from woxa99's pull request
  #20, Refill Focus from Gamen0ut's pull request #56). The Focus meter, the bar behind slow motion while you aim, is the
  player's special ability (slot 0). Unlimited Focus tops it up four times a second through the game's own charge
  native, so slow motion lasts as long as you aim; Refill Focus fills it now, and its row shows the meter (13 is full at
  Focus level 1). For whoever you control, while their Focus is on: a character the story hasn't given Focus yet is left
  alone. Through the named special-ability natives #56 checked in game (the bar stayed full through 45 s of Focus), not
  #20's unnamed setter; nothing in the game is patched.
- **Criminal Profile** (Player; lixiangwuxian, pull request #35, and Gamen0ut, pull request #55). Jason's and Lucia's
  profile, Professional, Hardened, Violent, Psycho or Irredeemable: pick one and press Enter and the character has it at
  once (the pause menu and the check-in screen follow), set the exact **Score** behind it (-100 to +10), or **Lock** it,
  so the game's changes as you play are undone within a second. The profile is the game's "temperament" score, set
  through the game's own setter (#35's research; #55 moved it a step at a time through the crime-event native, which
  isn't needed); Irredeemable is a separate condition, set and taken away at once (#55, checked in game, kept through a
  save / reload). Both pull requests' locks are one here, checking once a second and stepping in only when the game moves it.
- **Relationship** (Player; Gamen0ut, pull request #57, checked in game on 1.0.2.1). Jason and Lucia's relationship, 0
  to 100: the value and the range the story allows right now, **Set Relationship** to any value (even outside that
  range, with the matching grade) and **Lock Relationship**. The game refuses a value outside the range, so, as
  oakboat/gta6master does, the range is widened for the call and put back at once, with every field checked first
  (game build 1.0.2.1 only). Kerosene's version builds for the simulator too (#57's game-memory code was Windows-only).
- **Six stars and Lock Wanted Level** (Player > Wanted Level, a new page; Gamen0ut, pull request #58, checked in game). The wanted rows
  get a page of their own (Never Wanted stays on the Player page too, and the Wanted Level row shows your stars): Clear
  Wanted Level, Stars **0 to 6**, Set Wanted Level and **Lock Wanted Level** (set back within a second; Never Wanted
  wins). A raise to 6 used to stop at 5: the wanted score is capped one point under the 6-star threshold, and the game
  lifts that cap itself (SET_MAX_WANTED_LEVEL(6) and _SET_MAX_WANTED_LEVEL_2(20000), traced in game) when it gives the
  6th star, so level 6 does the same; any lower level puts the 5-star cap back. #58's separate 6 Stars switch is the
  6 on the Stars row here (Lock keeps it).
- **Lock Cash and Lock BuckMe** (Player > Cash & Bank; Gamen0ut, pull request #58, checked in game). Lock Cash keeps
  your story character's wallet at its locked amount (spending and earning are undone within 2 s; spent to $0, it's
  paid back in the new Add Cash way); Lock BuckMe tops the balance back up when it drops. Add / Set change the amounts
  they keep.
- **Reveal Map works at last** (World; Kyuhl, pull request #48). The fog reveal native does nothing for a fog-map hash it doesn't
  know, which is why every name tried did nothing: read from the running game, there is one fog map, 0x36548962. Reveal
  Map clears the fog from the whole pause map (about 420,000 points, a few milliseconds of calls a frame instead of #48's
  fixed 500, so it's quicker without a stutter). It can't be undone (the cleared fog is saved, and the game can only fog
  the whole map again), so it asks for a second press.

Fixed
- **A freeze, then a crash, when a Bluetooth controller dropped under Nerr** (ViceHook, `larp-support` commit
  a204bbb). ViceHook read the layer's SDL gamepads by calling SDL from the game's script thread; while Nerr's input
  thread held SDL's lock for a dropped DualSense, the game waited on it until its watchdog ended it. ViceHook now keeps
  what the layer itself reads through SDL_GetGamepadButton and SDL_GetGamepadAxis and never calls SDL. Pads still reach
  Kerosene the same way under every larp. ViceHook still reports 0.3.2.
- **The Wardrobe mixed up peds** (since 0.10.0). It kept what it knows of each ped (the look it put on, the clothes to
  put back, Stay Undressed) under the first half of the ped's handle, which in this build is the same for every ped
  of a session, so each ped it touched wiped the last one's. It now keys by the whole handle (Animal Controls too).
- **The larp install guide listed the wrong hotkeys** for Ghost Observer and First Person: under larp they are F4 and
  F12 (since 0.9.1), not F6 and F5.

Changed
- **Add Cash works from $0, and for the character you control** (Player > Cash & Bank, EXP, build 1.0.2.1). It pays
  the character's own inventory through the game's own transaction, as when the story pays you, so the game creates the
  cash item for an empty wallet (before, you needed at least $1 first), and an NPC or model you play as that has a
  wallet of its own gets the cash. The **Cash** row shows the cash of the character you control ($0 for an empty wallet,
  "no wallet" for an NPC without one), and Add Cash only reports success once the balance has gone up. Set Cash still
  sets your story character's wallet. The method is worldsmith's (worldsmithh and its contributors, GPL-3.0-or-later,
  used as research, no code taken); the 1.0.2.1 addresses were found by woxa99 (pull request #20); the code is
  Kerosene's own and checks every function's bytes first, like the rest of the wallet.
- **Translations:** every new 0.10.1 text is in Simplified Chinese too (205 texts, with 23 from 0.10.0 that had none),
  and in `data/locales/en-US.ini`, the translators' list. Criminal Profile shows Jason's and Lucia's names translated. The
  new Chinese was written for this release, following xuanwoa's terms; a review by a native speaker is welcome.
- **Set Wanted Level** says the level you asked for: the game applies it a moment later, so reading it at once said
  0 (Gamen0ut, #58). Turning Never Wanted off puts the cap back at 5 even after a 6-star chase.
- **Long program paths:** the layer is read from the program's full path even when it's longer than 260 characters.
- **`state.ini` knows which run of the game wrote it.** It keeps your hidden story character across a hot reload; now a
  reference left by an earlier run, which could name another ped now, is never taken for yours (woxa99, #20).
- **Menu rows that rebuild their own page:** an action or option that does it (most saves and deletes, Show Rejected Models) no longer runs from
  the row it replaces (woxa99, #20, for actions).
- **Restore Original Character** while you already are your story character clears what it remembered, and your story
  character's persistent record is now found through `_GET_PERSCHAR_INDEX_FROM_PED_INDEX` first (woxa99, #20).
- **Menu rows can have a second action on Right** (woxa99, #20); the footer names it ("Right: Save Here"). Saved NPCs,
  Saved Character Looks and Character Looks use it.

## 0.10.0-alpha (2026-12-08)

**Addons: other plugins can now add their own pages to Kerosene's menu.** Copy an addon's `.asi` next to `Kerosene.asi`
and its pages show under **Addons** on the main menu, drawn by Kerosene like its own; making one takes one C header and
two functions ([docs/ADDONS.md](docs/ADDONS.md), [kerosene.gg/addons](https://kerosene.gg/addons/)). The addon API is by
[NaVAWU](https://github.com/NaVAWU). Also new: Body Shape for Jason and Lucia, a wardrobe for any ped, Character Looks,
310 animals you can play as, Simplified Chinese, and the menu in full screen again.

Added
- **Addons: your own pages in the menu** ([pull request #30](https://github.com/ACDevkit/Kerosene/pull/30), by
  [NaVAWU](https://github.com/NaVAWU)). An addon is a separate `.asi` that sits next to `Kerosene.asi`; its pages show
  under **Addons** on the main menu, drawn by Kerosene like its own. Install one by copying it into the mods folder and
  restarting the game (or pressing Insert). **Addons > Addon Settings** switches each addon on or off (saved), shows
  its status and last error, rescans, and sets the fault guard and the **Limits** (jobs, rows, pages, events,
  notifications, log lines, list entries). Every call into an addon is guarded: a crash is caught and logged, and an
  addon that crashes three times in 30 seconds is switched off until you switch it on again. Addons are native code in
  the game process: only install ones you trust.
  For addon makers: one plain C header (`include/kerosene_addon.h`, API 1.1) and two exported functions. An addon can
  add buttons, switches, numbers, lists, links, live text, headings and text prompts, keep values between sessions,
  add vehicles, peds, scenarios, locations and themes to Kerosene's lists (from files in
  `mods\Kerosene\addons\<id>\` or from code), run a function every frame or as a job that may wait, and be told
  when the menu opens or closes, Kerosene spawns a ped or vehicle, the player's model changes, the player teleports,
  Turn Everything Off or Reload Data Files is used, or clean mode changes. [docs/ADDONS.md](docs/ADDONS.md) has
  installing, a first addon in a few minutes, how it works and the reference. Two examples build with a double-click:
  `examples\example-addon` (one of each row, saved values, events, a car for the spawner, a button that crashes it to
  try the guard) and `examples\chaos-addon` (a random effect every 30 seconds). Reworked on merge for 0.10.0: addon
  text is translated like Kerosene's own (Chinese Addons pages, and the NPC Inspector's scenario list finds addon
  scenarios under Chinese too); number formats may have `%%`; a text prompt more than 64 rows down a page answered as
  the wrong row; the ped made for your own body on a model change isn't reported as a spawn; an addon without lists of
  its own no longer reloads every list (restarting the model checks) when it starts or stops; events nobody listens to
  aren't queued; addons never take the last 8 of the worker's 32 job places; a second copy of a crashed addon is
  refused; nothing new starts after Unload Kerosene. 153 simulator checks.
- **Wardrobe > Body Shape: Jason's and Lucia's body, size, face, clothes fit and bounce** (EXP, game build 1.0.2.1
  only). From the [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor) by
  [Modmee](https://github.com/Modmee), used with its author's permission and written again as Kerosene's own code inside
  the menu; Modmee is built on the research of KLVS and Z-ROX, and the body controls' names come from SixNG by
  holdmysocks (OpenVI by TheoBIET). What's there:
  - **Body Fat** and **Body Muscle** move every body part at once; six pages (Chest, Belly & Waist, Hips & Butt, Legs,
    Arms & Shoulders, Back & Neck) fine-tune 36 of the game's own body controls: fat and muscle per part, breast size,
    height, spacing and roundness, cleavage, hip width and height, butt size, love handles, biceps, triceps and more.
    Each slider runs left (less) or right (more) from the character's own body.
  - **Body Size**, 100% (the character's own) up to 125%. Never smaller than their own. **Stand Straight When Taller**
    (on) lifts the hips and straightens the legs, so a bigger body doesn't walk on bent knees.
  - **Face Shape**: 30 sliders for the head, jaw and chin, cheeks, eyes (iris and pupil too), ears, teeth and neck,
    with Random Face and Reset Face. Head and eye growth are capped.
  - **Clothes Fit**: clothes further from the body or closer at the chest, waist, hips, legs and shoulders, the bust of
    a bra or top, shoulder width and arm length.
  - **Bounce**: breast and butt bounce on a spring that follows the body, with softness and settling. Off by default.
  - **Random Body**, **Reset Body** and **Reset Everything**.
  Jason and Lucia each keep their own settings, saved in `Kerosene\bodyshape.ini` and put back every time you play
  them; a model you became in Peds is never changed (adults only, and a model's body isn't the character's). Unload
  Kerosene puts the character's own body back. Face, fit, bounce and standing use a hook on the game's skeleton-posing
  routine that a game thread never falls into freed memory from, even after an Insert reload; every game read, write
  and call is guarded, and a fault switches only that part off. Not to be used together with the Modmee Character
  Editor itself (both hook the same routine: Kerosene leaves it alone and says so). 19 simulator checks.
- **Simplified Chinese** ([pull request #15](https://github.com/ACDevkit/Kerosene/pull/15), by [xuanwoa](https://github.com/xuanwoa), with
  [wangziyi12939](https://github.com/wangziyi12939)'s zh-CN work on that pull request): Menu Settings >
  Language (saved as `language=zh-CN` in settings.ini; reload Kerosene to apply). Menus, descriptions,
  notifications, ESP and overlay labels, and names of vehicles, peds, weapons, locations, animations and wardrobe
  items. Anything without a translation stays in English. Titles that aren't Latin letters are drawn in the normal
  font (Pricedown has Latin letters only); wide characters are measured as two and Chinese text wraps between
  characters. Translations live in `Kerosene\locales` (`docs/TRANSLATING.md`, `tools/validate_locales.py`); one whose
  `%d` / `%s` don't match the English is skipped at load, so a bad entry can't crash the game.
- **One wardrobe for any ped: NPCs, spawned peds and models you became** ([issue #1](https://github.com/ACDevkit/Kerosene/issues/1),
  path by [nvianin](https://github.com/nvianin), EXP, build 1.0.2.1). Jason and Lucia keep their wardrobe as it was.
  Every other ped gets the same page, on its live look: **NPC Inspector > Clothing** (it was N/A) for the selected ped,
  **Peds > Spawner > Clothing** for the ped you spawned last (a spawned ped also becomes the inspector's selection),
  and **Wardrobe** itself when you became a model in Peds (it follows you through model changes). On it:
  - **Wearing Now** lists every piece of clothing on the ped, its own clothes included (named from the catalog, or
    "jackets piece 0x..."), never its body; select one to take just that piece off.
  - **Clothing** and **Hair & Body**: the catalog pieces that have a version for that body (asked of the game's key
    builder once per body type, since most colours carry no gender tag). The game loads it, what it covers comes off
    first (clothing only over a body; accessories and hair always), it goes on in place, and whatever else is then in the
    same place comes off: a new hair or brow colour replaces the old one instead of piling up behind it. Colours only
    show on the catalog's hairstyles; on a ped's own hair Kerosene says to put one on first.
  - **Take Off Everything** and **Stay Undressed** (for the selected NPC too).
  - **Put Clothes Back**: the look from before Kerosene's first change to that ped, put back exactly (the game's own
    pieces too, from their keys).
  - **Outfits**: five per model, saved as the pieces' keys; wearing one loads all its pieces together.
  - **Dress Like Me** / **Dress Me Like This Ped**: copy a look between you and the selected ped; a piece with no version
    for the other body is left out and reported.
  How: every worn piece's definition holds its item at +0x50 and the game's record of it its 12-byte key; the key for a
  body (0x01A67930, every LOD), the loader (0x007A0E80, no callback, polled with 0x019E4DD0), the game's script command
  `_0x33E80177B03DA5B6` to put a piece on, and RemoveMetaPedItem (0x019E50C0) to take one off. The game's async
  StreamAndEquipItem (0x02F800E0) isn't used: its completion holds on to the ped, the crash nvianin hit. Pages ask the ped's
  gender once (not once per catalog item), per-ped state is dropped when the ped is gone, nothing runs per frame unless
  Stay Undressed is on. Every routine checked against 1.0.2.1 and signature-guarded. 31 simulator checks.
- **Character Looks: any ped in one of its model's own looks** ([pull request #26](https://github.com/ACDevkit/Kerosene/pull/26),
  by [dschmidt10](https://github.com/dschmidt10), EXP, build 1.0.2.1). A model such as cs_mandy has a list of whole
  outfits in the game's outfit data (`outfit:<model>#look=N`); the game gives a ped one at random and never picks some
  of them (Mandy's look 1). **Wardrobe > Character Looks** (when you're a model from Peds), **NPC Inspector > Clothing >
  Character Looks** and **Peds > Spawner > Clothing > Character Looks** list the ped's model's looks (Look 0, Look 1...)
  and put the chosen one on where the ped stands, through the game's own dressing; **Next Look** steps through them.
  The model changer says how many looks a model has when you become one with more than one. Put Clothes Back undoes a
  look; a look switches Stay Undressed off. When the game dresses the ped again itself (a cutscene, a respawn, a model
  change) it picks its own look. Lab: `looks [$ped]`, `wearlook N [$ped]`.
  How (the call order from the Protagonist Swap Mod, [Sweet-Victory](https://github.com/Sweet-Victory/protagonist-swap-mod),
  each routine read again in the 1.0.2.1 executable): the model's record and number from the game's own lookup
  (0x000BF810), each look's 12-byte key (0x05B56080; past the last look the game gives its invalid key), the look's
  files asked for, then DirectEquipItem (0x019E4E60) in its whole-look mode with the stamp of the look's outfit record
  (0x02778940, +0x3D8). Reworked on merge: any ped, not only you through the game's player pointer (the ped found from
  its reference like every MetaPed call); the game's model lookup called instead of copied; a model's looks read once;
  first bytes of all six routines checked, every call guarded, a fault switches it off for the session; it runs as a
  job, so the menu never waits. With the PR's in-game finding of 2026-12-08: waits in seconds, not frames (the first
  time a look is used its files come from disk, slower than 30 frames at a high frame rate): dressed as soon as the
  files are in (polled with 0x019E4DD0), else tried after 0.75 s and every 0.25 s for up to 10 s.
  **The look's files are asked for with RequestMetaPedAsset (0x007A0E80), the wardrobe's request for one piece, not the
  PR's LoadLook (0x05BAFA20).** Checked in game under larp: LoadLook faulted on every look whose files weren't already
  in (only the look Mandy wore and the one a spawned Mandy wore went on; asking again 10 times never helped). It takes
  the model-streaming lock (0x074FC280 through 0x000FD6E0), which keeps its per-thread state in TLS slot 0 (+0x1438,
  +0x1440); on a plugin's script thread slot 0 isn't the game's block (14 under larp, 33 under VIctory), so it faults,
  or writes into another module's TLS where it doesn't. A look's key is a MetaPed asset key like a piece's, and the
  resident check and the outfit record already find it through that request's asset table (0x00B47170). Asked again
  every second while the files aren't in, given up after 3 asks the game turns away. **Checked in game** under larp:
  all nine of Mandy's looks go on, each in about half a second.
  30 simulator checks for character looks and story models (307 in all): the simulator runs the same waiting and
  asking loop against a stand-in for the game.
- **Animals: 310 of them, by class and habitat.** Peds > Ped Spawner > Animals and the model changer's Animals page
  now open on Mammals (124), Birds (82), Reptiles (32), Fish (54), Amphibians (7) and Crustaceans & Insects (11), then
  Land (150), Water (86) and Sky (74), and All Animals A to Z; search finds them by name. The list was 94 models under
  one Animals heading, most shown by their model names; it is now every animal model in the game's name list (the
  `cra_` / `crb_` / `crc_` / `crf_` / `cri_` / `crm_` / `crr_` and `a_c_` models), each with an English and a Chinese
  name (Boxer (Male), Bald Eagle, Bull Shark...). A numbered family with a gap gets the missing numbers too; as with
  every ped, a model the running game rejects is hidden. `tools/gen_animals.py` writes the list. A peds.txt from an
  older install (one Animals heading) gets the built-in 310 in place of its animals, so an update that keeps the old
  data folder still shows them (logged); `test_build.cmd` now copies peds.txt too.
- **Animal Controls** (Peds > Ped Spawner > Animals > Animal Controls; on by default, `animal_controls` in
  settings.ini). When you become an animal: **R / pad B attacks** the ped in front of you: within reach it bites where
  it stands, a few metres away it pounces at the ped and bites when it lands (a dog 45 damage, a bear or alligator 90,
  a small animal 10, and the ped is knocked back), with nobody near it snaps at the air. The game's own attack task
  only plays the bite and is ended after 0.7 s, or as soon as the animal starts chasing, so it never runs off.
  **Space / pad A jumps** (an animal with no jump of its own hops); **E / pad X calls** (a dog barks, others growl,
  hiss or snort at the nearest ped, or cry out with nobody around; the call ends after about a second). **Nothing
  moves the animal but you:** its own reactions are blocked, and if it moves on the ground with no key or stick held,
  its tasks are cleared at once. **Birds fly**: Space takes off, then they fly where the camera looks (W / left stick forward,
  Space and Ctrl or the triggers climb and dive, Shift faster), X / pad B lands. Becoming an animal puts its animal
  weapon in its paws when the game has one (bear, cougar, alligator, horse, shark, snake, or the generic one), shows
  the controls, and says when a water animal is on land. Nothing fires while the menu is open. The page also lists
  what you are and each control as a button. 21 simulator checks.

Fixed
- **Outfits weren't saved, didn't come back as they were, and only showed for the model you were.** Outfits for any
  ped were filed under the model's name as the menu shows it, in lower case ("model.cs mandy_1"), and the routine that
  writes `outfits.ini` drops any key with a space (left from cleaning an 0.4.0 file): every ped in the lists has one,
  so **no outfit was ever kept**. The shown name also changed with the language. And they were kept per model, so the
  Outfits page only showed the ones of the model you were. Now there are **ten outfit slots for any model**
  (`slot.N = cs_mandy|...` in `outfits.ini`), shown on every Outfits page (the Wardrobe as a model, NPC Inspector >
  Clothing, Peds > Spawner > Clothing): **wearing one of another model applies the whole thing**: you become that
  model in that outfit, and an NPC is swapped for a ped of that model where it stands (the inspector selects the new
  one; Jason, Lucia and bodyguards are never swapped). Save Current As... saves into any slot, Delete an Outfit...
  empties one. Jason's and Lucia's Wardrobe > Outfits list the slots too, by model name right under their own five
  outfits ("Cs Mandy: Outfit 1": you become that model; saving their own is under Save Current As...), and the Wardrobe as
  a model lists your story character's own outfits (back to them in it). An outfit filed per model by an earlier
  0.10.0 build moves into a free slot the first time an Outfits page opens. Wearing one was a strip and a redress, so it wasn't 1:1: hair piled up (an
  outfit's hairstyle went on next to the one worn), a ped with no body under its clothes kept its clothes under the
  outfit's, and every piece was taken off and loaded again. Now it's a difference: what the outfit doesn't have comes
  off, what it has and the ped lacks goes on, the rest stays (covering clothes on a ped with no body under them, and
  hair, only come off where a piece of the outfit takes their place; a hairstyle is never just taken off, as the ped's
  own hair may not come back). A story model's own clothes have no key, so its outfit is saved as **its look plus what
  was put on it and taken off it** (`look:N`, the pieces' keys, `-ITEM`): Vicki in look 1 with a hat comes back as look
  1 with the hat. One whose look Kerosene hasn't seen yet isn't saved (it says to put the look on in Character Looks
  first) instead of saving an outfit that can't come back. A piece that can't be saved at all is kept if the ped still
  wears it. Dress Like Me and Dress Me Like This Ped use the same (with the look when both are the same model).
  **Jason's and Lucia's outfits** lost every piece worn on the live look (one the game wouldn't add to the wardrobe):
  they're saved now (`live:ITEM`) and put back on the live look; a piece the wardrobe no longer holds is added again,
  or worn on the live look, instead of being skipped. 14 simulator checks (321 in all).
- **Story models like Mandy didn't undress, and Wearing Now listed their body** (found with Character Looks, in game
  under larp). Take Off Everything and Stay Undressed only took Mandy's accessories off ("no body under its clothes"):
  her body isn't the basetops / basebottoms layers of Jason, Lucia and the ambient peds but **bodyuppers /
  bodylowers** (3817131D / 44925BFD; with skintone, brows, lashes, their colours, haircolor and three makeup layers:
  names found by hashing candidates, they're in no category table). Those now count as the body: her clothes come
  off, the body stays. Wearing Now listed her body parts, so selecting one left a hole where it was: Wearing Now (and
  Put Clothes Back, Outfits, Dress Like Me) now only take clothing, accessories, hair and beards, catalog pieces and
  pieces Kerosene put on, never a piece in a category Kerosene can't name. Put Clothes Back on a story model: the game
  keeps no key for its own pieces (Mandy's 34: none), so they can't go back one by one; every look Kerosene puts on is
  remembered by its pieces, and when the look the ped wore before Kerosene's first change is one of them, Put Clothes
  Back puts that look on. When it isn't known yet, nothing is taken off and it says to pick the look in Character Looks.
- **As an animal you could only walk and run.** The game gives a player animal its movement and nothing else, so
  attack, jump and call did nothing. Animal Controls (above) add them; every attack, call and correction is logged
  (`animal:` lines in ViceHook.log).
- **The Wardrobe only listed owned items, and unowned ones wouldn't go on.** Its Wardrobe Items Only switch started on,
  so each category showed what the character owned; it now starts off. And for most unowned pieces the game reports the
  give done but never adds the piece ("the game wouldn't add ..."): Jason and Lucia now wear such a piece anyway, on
  their live look the way any ped does (it shows as Wearing, and in Wearing Now, where it comes off again). It isn't in
  the wardrobe, so a wardrobe change, a safe house or a respawn dresses them without it.
  Checked against the game: catalog_sp holds 4,859 clothing and 1,452 cosmetic items, the 6,311 the Wardrobe lists; its
  other item classes are vehicle and weapon mods, documents, collectibles and consumables.
- **Run Speed barely did anything: now up to 5x.** The push behind it was capped at 1.5, so even the top of the
  1.5x slider only took a sprint from 7 to about 8.4 m/s. Run Speed now goes 1x-5x (steps of 0.25) and a controller
  finds the push that holds the speed you pick: 2x sprints at about 14 m/s, 5x at about 35 m/s, walking and running
  scale the same way. It pushes the way you actually move (strafing while aiming too), only on foot and on the ground,
  and not while you're blocked by a wall or a car. There's no push in the air, and a push that slips through on the
  frame you leave the ground is taken back, so a jump keeps your run speed but can't fling you.
- **The menu didn't show in full screen** ([issue #14](https://github.com/ACDevkit/Kerosene/issues/14), reported by
  many on larp, LarpCity and larp-amd; Alt+Enter didn't help). The cause was in ViceHook, which draws the menu, the
  console and the notifications in its own see-through window over the game: it picked the game's window once, about
  9 s after start (the biggest window of the game), and hid the overlay whenever that exact window wasn't the one in
  front, so in larp's full screen it could stay hidden for good. The 0.9.2 note blamed exclusive full screen: larp's
  full screen is a borderless window, so that wasn't it. The ViceHook in both zips (larp-support build, still reports
  0.3.2) now covers whichever of the game's windows is in front, decided every time; works in physical pixels
  (per-monitor DPI), so it lines up on a second monitor or another scaling; stays above the game; and makes its window
  again if drawing fails. ViceHook.log says where it went and, when a menu is drawn but can't be seen, why
  (`overlay: ready`, `overlay: covering window ...`, `overlay: a menu is drawn but not shown: ...`). An empty
  `overlay-legacy-dpi.txt` beside ViceHook.dll turns the DPI change off. **Checked in game** by two players in full screen
  (LarpCity 1.2.5 rc1 at 2560x1440, larp-amd at 1920x1200). Kerosene's own full-screen log line now points at this.
- **Police Stockade and Police Tempesta spawned as wheels and lights only** (reported 2026-12-07). In GTA VI the body
  is a part too (the plain Stockade's D4F4F125, the Tempesta's 5CB36189), and applying a preset takes off every part
  it doesn't list (the game's routine 0x03815BE0). Their police presets (Stockade 0x526BC3A0 and 0x6459677B on kit
  0x9E5792E8, Tempesta 0x691E2C3B on kit 0xBADBDC96) don't list it, and their kits don't even have it, so the shell
  went. Now the body is put back right after the preset, with the game's own add-part routine (0x03D1E560: no kit
  check, unlike the fit native; first bytes checked, guarded, 1.0.2.1 only; `vmods::addPart`). Only the parts the
  plain kit has and the police kit lacks go back (from each kit's item list in vehicleinfo.zmt): putting back
  everything the preset took off brought the plain livery back too. Next / Previous Preset does the same on those
  kits, and lab `vkeep HASH` applies a preset that way. Applying a preset again, a later SET_VEHICLE_FIXED,
  REQUEST_VEHICLE_HIGH_DETAIL_MODEL or SET_ENTITY_VISIBLE, the preset on the frame the car exists, and the fit native
  changed nothing (in game, 2026-12-07; `research/vehicles/NOTES.md`). **Checked in game**: both spawn with a body.
- **They weren't police cars anyway**: the game files give the Stockade's police preset only a roof light bar and
  the shared police items, and the Tempesta's only black paint and rims; in game the first is the Gruppe Sechs van
  and the second a plain black Tempesta (no lights, no siren). So they're renamed and moved: **Gruppe Sechs
  Stockade** (Emergency & Military) and **Tempesta (Black)** (Super, next to Tempesta (Wrapped)). Police & Service
  has 20 versions.
- **The tracker fix could put a plain Stockade on that preset.** Its tracker-free fallback listed the harpoon preset
  0x6459677B (same kit); it now never picks one of these presets for a plain car (`vpresets::bodyless`).
- The 0.9.2 attempt at the missing body (making the car visible after the kit change, after a 10-frame wait) is gone:
  it changed nothing, and versions spawn that much faster. Simulator: 2 new checks (207).
- **No Ragdoll didn't hold against explosions** ([pull request #16](https://github.com/ACDevkit/Kerosene/pull/16), by [lemonteaau](https://github.com/lemonteaau)): with God Mode and
  No Ragdoll on, tank shells and RPGs at six stars still knocked you down, then the slow get-up. No Ragdoll is now
  held every frame (it was every 500 ms), and besides `SET_PED_CAN_RAGDOLL` it blocks the player's bumps
  (`SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT`) and every cause the ragdoll blocking flags name, `0x3EFFF` (all but
  dead peds; bodyguards already use the same native). Switching it off undoes all three. With falling blocked, the
  game's high-fall task never ended (it ends in a ragdoll) and you stayed flailing on the ground, so a landing from
  3.5 m or more, or a stop in the air on a ledge, now stands you up at once (`CLEAR_PED_TASKS_IMMEDIATELY`).
  **Checked in game** by lemonteaau under larp: 30 min of six-star fighting, 40 bursts of explosions within 20 m,
  never a ragdoll or a get-up; 30 m and 45 m drops. Added on merge: never during a teleport or across a jump of more
  than 15 m in a frame (a teleport, not a fall), and a character switch gives the ped left behind its ragdoll back.
  While it's on, missions can't knock you down either, and a mission's scripted drop is stood up too (1.0.2.1 has no
  cutscene native to tell). Simulator: 11 new checks (218); the whole suite and every teleport also pass with No
  Ragdoll on from the start.

Changed
- **Menu Settings > About credits the contributors:** nvianin (the wardrobe for any ped, issue #1), dschmidt10
  (Character Looks, pull request #26), lemonteaau (No Ragdoll, pull request #16), arcalone (Take Off Everything,
  issue #13) and NaVAWU (Addons, pull request #30), beside xuanwoa's translation; and Modmee, KLVS and Z-ROX, and
  SixNG by holdmysocks for Body Shape.
- **A tidier Player page.** Rows now run in the order players reach for them: God Mode, Heal & Restore Vitals, Never Wanted and
  the wanted level rows, then Noclip, Unlimited Stamina, No Ragdoll and Run Speed, then Invisible, Police Ignore You,
  Everyone Ignores You, Freeze Player, First Person and Bring Other Protagonist. The eight cash and bank rows (Cash, Cash
  Amount, Add / Set Cash, BuckMe, BuckMe Amount, Add / Set BuckMe) moved to their own page, Player > Cash & Bank. Nothing
  was removed or renamed, and your saved settings are unchanged.
- **Peds no longer has its own Wardrobe row.** "Wardrobe (Jason & Lucia)" on the Peds page opened the same Wardrobe as
  the main menu, which now covers any ped you control (Jason, Lucia or a model you became), so the second way in is
  gone. Peds > Spawner > Clothing dresses the ped you spawned.
- **Main menu: Addons** sits between Mission and Menu Settings (see Added).
- `tests/sim/run_sim.sh` copies the data folder's subfolders (locales, pricedown, themes) again; without them it
  stopped before the first check.

## 0.9.2-alpha (2026-12-07)

Fixed
- **Spawned cars came with a tracker** (requested by many). Cause: in GTA VI a tracker is a vehicle part, like a rim or
  a lightbar, and it comes with the car's factory preset. 584 of the game's 3,344 presets fit one (integrated_tracker
  344, advanced_tracker 179, military_tracker 61), on 103 of its 327 models: every Sports car, 5 of the 7 Supers, most
  expensive SUVs and sedans, the military vehicles, and 31 of the 45 Police & Service presets. A spawn gets one of its model's presets
  (the game picks), and Police & Service rows apply a police preset, so most spawns you'd pick were tracked. Read from the
  game files (`research/vehicles/tracker_presets.py` writes `src/tracker_presets.inc`). Fix (`src/trackers.cpp`):
  every vehicle Kerosene spawns is watched for its first seconds:
  - the tracker slot is read with the game's own part reader (and the car's mod items), and the tracker is taken off
    with the game's own remove-part native, the way the game's scripts do (0xBAF45734DD937C4E, each tracker item and
    the slot name `tracker`);
  - checked again: if it's still on (or this build can't read the slot and the car's kit has tracked presets), a
    plain spawn is put on one of its model's tracker-free presets (its own kit's first, so it looks closest; paint and
    trim can differ) and the remove call runs again. 87 of the 103 tracked models have a tracker-free preset; the 16
    that don't (Astron, Cavalcade, Dubsta, Hermes, Spritz, Gresley XT, Ripley, the military ones, Riot, Ambulance,
    Fire Truck, Dibnah) rely on the remove call;
  - police and captured versions keep their preset (that's the version you asked for): remove call only, and if the
    game won't take it off you're told ("Couldn't remove the tracker from Police Lowline");
  - looked at again 1.5 s and 5 s later; if the game put it back, it's taken off again (4 times at most).
  Nothing waits: one step per frame at most, on the UI fiber. Next / Previous Preset (Vehicle Options) does the same when
  the preset you pick has a tracker (your pick stays). ViceHook.log has a `trackers:` line per car.
  New rows: **Vehicle Spawner > No Trackers** (on by default) and **Vehicle Options > Remove Tracker** (any car you're
  in, a stolen one too; its value says what's in the tracker slot: None, Fitted, or ? when the build can't read it).
  Simulator: 15 new checks (the remove call works; the game ignores it; a police version; No Trackers off; Remove
  Tracker). **Checked in game** (2026-12-07): spawned cars come without a tracker. The in-game check is in
  `research/vehicles/NOTES.md`; ViceHook.log's `trackers:` lines say which way each car went (taken off, or a
  tracker-free preset).
- **Wardrobe: putting a piece on or taking one off moved you into the safe house and changed nothing** (reported
  2026-12-07). Every change respawned the story character so the game would build the new clothes; the game puts a
  respawned story character where it keeps them (from chapter 2 on, the safe house), and the respawn could come back
  in a default outfit. Nothing is respawned now:
  - The wardrobe's worn flags change as before (the game dresses the character from them later too).
  - **What comes off** (a piece taken off, or the piece a new one replaces) is taken off the live character through the
    game's MetaPed removal, like Take Off Everything: just the categories its wardrobe category uses (Hoodies: hoodies
    and sweatshirts; Shoes: shoes and boots; Bags: backpacks, handbags, duffle bags, straps and slings...).
  - **What goes on** is put on by the game's own dressing, in place: Kerosene runs the sequence the game uses to dress a
    ped (0x0384FA70 in 1.0.2.1): a look inventory tied to the ped, filled with every piece the wardrobe says is worn
    (the new one included), built, and put on by the game's own completion code. Given no pieces, the game dresses the
    character in its own record of the look instead, which brought the old top straight back (in game, 2026-12-07). Every routine's first bytes are checked and the calls are
    guarded, as for Take Off Everything.
  - **A new piece replaces whatever covers the same part of the body**, not only a piece from its own menu category: a
    dress or jumpsuit replaces the top and the pants, a hoodie or shirt the T-shirt, pants the shorts or skirt, a hat
    the helmet, and a bra or bikini top replaces the top so it shows. Layers stay (a jacket or vest over a top, a top
    over a bra, socks in shoes). Before, a dress, a shirt from Shirts or a bra went on under the top and pants that
    stayed worn, so only T-shirts and tops seemed to change.
  - A piece that isn't found on the character by its wardrobe category (Lucia's bike shorts were in another one) comes
    off another way, whether it was taken off or replaced: the clothes come off and the game dresses the character in
    the wardrobe without it. Hair, hair colour, makeup, tattoos and nails can't be taken off on screen (the game keeps
    them): taking one off is refused with that reason before the wardrobe changes; put another on instead.
  The same path serves Clothing, Hair & Body, Wearing Now, saved outfits, the original outfit and **Put Clothes Back**.
  If the game's dressing shows nothing, the change stays in the wardrobe and you're told why; nothing respawns (only
  Restore Story Outfit, and other game builds, still fall back to the respawn). A change for Lucia while she's not in
  the world is saved and worn when she next appears; with Stay Undressed on, changes are saved and the character stays
  undressed. A piece held twice in a wardrobe counts by the copy being worn. Three other ways were tried in game the
  same day and dropped: the script call `_0x445E49C55E96BD9E` (only fills a look inventory), the revive re-dress
  0x01CF4740 (only puts headphones back), and the respawn with the move before control (the game kept the character in
  the safe house). ViceHook.log: `wardrobe: took off in place [...]` and `wardrobe: dress NAME in place: N on, N off,
  clothing A -> B, changed, ok`. **Checked in game** (2026-12-07, Lucia): tops, hoodies and pants go on, pieces come off,
  nobody moves. Simulator: hat off, T-shirt swapped, hat back on, T-shirt off, a piece in an unexpected category off,
  coveralls replacing the pants and pants replacing the coveralls, a hairstyle refused, a dressing that shows nothing
  (told, no respawn),
  Jason out of the world; no respawn in any.
- **Wardrobe > Take Off Everything did nothing** ([issue #13](https://github.com/ACDevkit/Kerosene/issues/13), found and
  diagnosed by arcalone). Cause: it cleared the wardrobe's worn flags and then respawned the character, and the respawn
  dressed it from its outfit again: the clothes were back about a second later. It also sent the body item (Female /
  Male, which the catalog lists under "Other") for removal, and counted every request as removed before reading
  anything back. Fix (`src/metaped.cpp`, arcalone's approach rebuilt from the issue and checked against the 1.0.2.1
  executable): the clothes come off the live ped through the game's own MetaPed removal routine (0x027AB720, the one
  its own scripts use), on whoever you control: Jason, Lucia or a model you became in Peds.
  - What comes off: every clothing category the ped has (tops, jackets, pants, shoes, socks, gloves, armour...),
    underwear and swimwear, and every accessory (hats, glasses, masks, jewellery, bags, holsters...), each with its
    alt / proxy versions. What stays: the two body layers (`basetops`, `basebottoms`), head, hair, eyes, teeth, nails,
    and any category Kerosene doesn't know. The categories are the game's own: 211 of its 241 named from its
    settings data (`research/wardrobe/metaped_categories.txt`).
  - A model without both body layers (some wear their skin in their clothes) only loses its accessories, and says so.
  - Checked at 0.3, 1, 2.5 and 4 s: anything the game puts back is removed once more; the notification counts what's
    actually off ("Lucia: 6 pieces off"), and ViceHook.log lists each category.
  - **Stay Undressed** (new toggle, Wardrobe, EXP): the game dresses the character again when it rebuilds the look
    (walking into a safe house or another interior, a respawn, some cutscenes), so one Take Off Everything doesn't
    last. With this on, Kerosene looks at whoever you control twice a second and takes off whatever has come back, within
    half a second, without touching the wardrobe. Turning it on also takes everything off now. It switches itself off
    when you put something on, change outfit, press Put Clothes Back, or the game puts clothes back more than 100 times
    in a minute. Session only, never saved.
  - The wardrobe isn't changed, so **Put Clothes Back** (new, Wardrobe) dresses Jason or Lucia again in place from
    their wardrobe (see the wardrobe fix above); so do a wardrobe change, a mission or a cutscene. Build 1.0.2.1 only: the routines' bytes are checked first,
    every call is guarded, and a fault switches it off for the session. Lab `mped [strip]` lists the categories.
  The other wardrobe actions no longer touch the body item either: putting on an "Other" piece took the body off,
  Wearing Now listed it (and counted it), and changing into a saved outfit could take it off. The Clothing and Hair &
  Body pages also open faster (one pass over the 6,311-item catalog and an index of what's owned, instead of a scan of
  the wardrobe per item). Simulator: the categories sent for removal for Lucia (underwear included), a model without
  body layers, and nothing to remove.
- **The pad didn't open the menu for some players, mostly in full screen** (reported on larp, gamingwithhomie's
  1.2.0 among them). Cause: Kerosene got menu keys and pad buttons only through ViceHook's key handler, and ViceHook
  passes them on only while the window it took for the game's is in front. When that check fails (it can in full
  screen), the pad got nothing. Fix: Kerosene now also reads the pad itself every frame (ViceHook's getPadState,
  which includes the PlayStation pads larp reads through SDL 3, or XInput), only while the game is in front. RB +
  d-pad left opens the menu and the d-pad, A and B work it whichever route the buttons come by, and a press both
  routes see counts once (the menu never opens and shuts on one press). Checked in game on larp 1.2.4 (windowed and
  Alt+Enter full screen).
- **Menu invisible in full screen** (reported). Cause: ViceHook draws the menu in its own see-through window laid
  over the game, not into the game's picture; exclusive full screen hides such windows, and ViceHook shows it only
  while the window it took for the game's is in front. Borderless / windowed full screen works (checked on larp 1.2.4
  with Alt+Enter). The drawing is ViceHook's, so what Kerosene adds is a check: when the menu is open, the game is in
  front and ViceHook's window still isn't showing after 2 s, ViceHook.log gets one line saying which window was in
  front, whether it fills the screen and which window ViceHook drew over. For players: use borderless / windowed
  full screen (Alt+Enter on larp) and leave Windows' full-screen optimizations on for larp.exe.
- **PlayStation pads under larp**: larp reads them only when `SDL3.dll` is in its bin folder; larp's package doesn't
  include it. Now in the README and the install notes (without it: DS4Windows or Steam Input).
- **Teleports to nature places put you under the map** (Locations, mostly Nature & Landmarks). The old landing held you
  800 m up and asked the game for the ground every 50 ms. The game streams collision around where *you* are, and from
  800 m up the ground is out of its range: cities came in after 3-5 s of hovering, the hills, rivers and coast of the
  countryside never did, and after 5 s you were dropped at z 5 ("no ground found (water?), placed near sea level"),
  under every hill, and fell through the world in a loop. Every teleport now goes through one landing (`teleport.cpp`):
  - you (or your car) are frozen and held low over the spot, 40 m first, then other heights in turn, while the ground's
    collision streams in under you; usually about half a second instead of 3-5 s in the sky;
  - you're put on the highest solid surface there once its answer has settled (a hilltop's detail can still be loading),
    with no fall speed; a car is set down by its own model height;
  - rivers, canals, bays and the sea: you land on the water's surface, not on the bed;
  - if the ground never loads (a place off the map), you're put back where you started, never left falling;
  - for 2.5 s after landing you're watched: sinking through the ground (collision not solid yet) puts you back on top,
    held until it is, twice at most, then back to where you started.
  Teleport to Waypoint, bookmarks, Go to Coordinates and Undo Last Teleport use it too. Exact spots (bookmarks, fixed
  locations, coordinates with a height, Undo) go straight there, held until the collision has loaded.
- **A captured police car came back as the plain car** (reported). In GTA VI a police car isn't a model of its own:
  it's the plain model with one of the game's police presets applied, which moves it onto the police mod kit and fits
  the lightbar, sirens, push bar, police rims and livery (a stolen police Lowline: kit 0x5542604E, the plain one
  0xA547B790; checked in game). Add Current Vehicle to List saved only the model. Now it also saves the car's presets
  and parts, under a name you type ("Police Lowline"); spawned again, the preset that gives those parts is applied.
  Captured vehicles go to their own `vehicles_captured.txt`, so an update's `vehicles.txt` can replace the old one
  (`test_build.cmd` moves Captured lines out of an old `vehicles.txt` first).
- A second teleport pressed while one is running is refused ("Still teleporting") instead of queued behind it.

Added
- **Wardrobe: pieces change where you stand** (see Fixed): Clothing, Hair & Body, Wearing Now, Outfits and Put Clothes
  Back no longer respawn the character. A new piece replaces whatever covers the same part of the body.
- **Wardrobe > Stay Undressed** (EXP): keeps the character undressed when the game dresses them again (a safe house, an
  interior, a respawn); session only, off as soon as you dress. **Wardrobe > Put Clothes Back**: Jason or Lucia dressed
  again in place from the wardrobe after Take Off Everything.
- **Vehicle Spawner > No Trackers** (on by default) and **Vehicle Options > Remove Tracker** (see Fixed).
- Lab `mped [strip]`: the MetaPed component categories of the ped you control, by name, and what Take Off Everything
  does on it.
- **install.bat in both zips: one-click install and update.** Extract the zip and double-click it. It finds the right
  folder by itself: `%LOCALAPPDATA%\victory\mods` (VIctory, foxhound, Ocean Drive) and/or `%LOCALAPPDATA%\darner\mods`
  (asks which when both are there); for larp, GIMZZY's build and larp-amd, the folder with `bin\larp.exe`: the one the zip
  was extracted into, the running larp, the one used last time, or a search of Desktop, Downloads, Documents and the top
  three folder levels of each drive (asks when it finds more than one, or lets you drag the folder in). Then it:
  - leaves exactly one Kerosene and one ViceHook: any other `.asi` with Kerosene's code in it (an older Kerosene.asi
    kept under another name, `ViceVI.asi`, a repackaged copy), any other `.dll` with ViceHook's, a `mods\mods` copy,
    and Kerosene files dropped where larp never loads them (`bin\`, larp's folder) are moved out;
  - saves everything it replaces or moves in `Kerosene-backup\<date>` next to the mods folder (the last 3 are kept),
    and keeps your settings, bookmarks and outfits;
  - asks before replacing a `bin\xinput1_4.dll` that isn't ViceHook's loader (another mod's);
  - won't run while the game does, checks every copied file against the zip, and needs no admin rights or internet.
  It's a plain batch file you can read in Notepad, and the manual steps in INSTALL.txt still work.
- **Police & Service versions** (Vehicle Spawner): 22 versions, read from the game files. Police: APC, Bison 1800, Blast,
  Brigade, Buffalo, Buffalo Classic, Buzzard (helicopter), Coquette, Gauntlet, Granger, Landstalker, Lowline,
  Lurepredator (boat), Montagne, Riot, Stanier, Stockade and Tempesta; Coast Guard Granger 3600LX; Military Patriot;
  Taxi Minivan and Stanier. Each is the model with one of its own police (taxi...) presets applied; spawn it again
  for the next one (they differ by department and livery: a police Lowline has six). Each preset's part list is read
  exactly from the model's vehicleinfo (the preset's range in the file's part pool), and a version is listed only when
  its parts are police parts (siren roof bar, police rims, cargo partition, the police-only parts every checked police
  preset shares) or taxi parts. Tested in game row by row: the first pass guessed which parts belonged to which
  preset and gave plain cars for half the rows; those rows are fixed, and the Aleutian, Bison 900, Burrito, Sovereign
  107, Scorcher, Verus, Vivanite, Allander and Shifter rows are gone (the game files have no police, taxi or news
  preset for them: the Shifter's "news" look was a plain zoo-branded van).
- **Wrapped Coquette and Tempesta** (Super): **Coquette (Wrapped)** and **Tempesta (Wrapped)**, the two wrapped looks the first Police Coquette and Police
  Tempesta rows gave, kept as their own rows.
- **Weather: every weather type of the game** (Time & Weather): the main list has the 33 weathers you see in the
  world (High Pressure, Clear, Sunny, Scattered Clouds through Haze, Mist, Fog and Sea Fog, Drizzle, Showers, Rain and
  Heavy Rain, Thunder, Thunderstorm, Tropical Storm, Hurricane, Sandstorm), and **More Weather Types** has the
  rest: classic, winter, spring, summer, autumn and mission weathers (all 165 the game can set, read from its
  weather.xml; Hail is left out: the game maps it to a weather it never loads).
  New: **Wind** (Calm to Gale), **Lightning Strike** and **Current Weather** (what the game shows now).
- **Snow and Snow Day** (Time & Weather, EXP): Flurries to Blizzard, and **Snow Day**. GTA VI has no falling snow of its own: every
  falling drop comes from the weather's rain module, and the only other look those drops have is hail. So Snow is the
  game's hail effect (white flakes falling) on a drizzle, rain or heavy-rain sky, plus the game's snow level, which no
  weather or native sets (Kerosene writes it, only on 1.0.2.1 and after checking the game code that reads it): snow on
  cars and specks on the grass. Thick snow on the roads isn't in this build's data. Off goes back to the weather
  before. Experimental: we'll keep working on it.
- **Vehicle Options > Next / Previous Preset**: the game's presets for the car you're in, in turn: paint and trim on a
  plain car (a Lowline has 4), department and livery on a police car.

Changed
- **Weather applies at once and stays** (reported: it didn't really change). Kerosene asked the game to jump to the
  weather's place in its current weather cycle, the way ViceMenu does; most weathers aren't in that cycle, so the game
  ignored them, and the rest drifted off again as the cycle went on. Now the weather is forced the game's own
  persistent way: clouds, light, rain and wind switch the moment you pick it, and the weather cycle waits until you
  pick Back to Normal Weather. **Keep This Weather** also stops the game's weather updates and puts your weather back
  within half a second if a mission or script changes it. Back to Normal Weather now really hands the weather back
  (before, a weather outside the game's cycle could stay), along with rain, wind and snow.
- **Rain** (EXP) uses the game's own rain modules (None, Drizzle, Light Rain, Rain, Heavy Rain) on top of any weather.
  The old Rain list set a value nothing in GTA VI draws from (tested: full rain drew nothing), and its Off kept that
  value at zero until the game restarted. Rain and Snow take turns: one replaces the other. Under larp the drops
  themselves don't draw yet, even in the game's own Heavy Rain (a rendering gap in the PC layer, not the weather):
  the sky, wind, thunder and rain sound do.
- **Vehicle Spawner: the game's own categories.** All 327 vehicle models of GTA VI (every model the game defines:
  checked against the game files, none missing) are now sorted the way the game sorts them, by the archive each one's
  body sits in. The 94 that were under "Unreleased & Uncategorised" are in their real categories (Super, Coupes &
  Sedans, Boats, Planes...), and the guesses are gone.
- **Go to Coordinates** takes just `X Y` too: you land on the ground there (`X Y Z` is still that exact spot).

Developers
- `release\install.bat` is the installer (one file for both zips: it sees `bin\xinput1_4.dll` beside it in the larp
  zip); `release.bat` puts it in both and writes the version into it. Options for scripts: `victory`, `darner`, `both`
  or a larp folder, `/y` (no questions) and `/nopause`. `tests\installer\run-tests.cmd` runs it against fake emulator
  and larp folders in `%TEMP%` (fresh installs, updates with second copies, both emulators, larp found by searching,
  the zip extracted into larp or into the mods folder, another mod's xinput1_4.dll, paths with spaces, brackets, `&`
  and `!`, backups pruned) and writes `last-run.log`.
- `research/vehicles`: `extract_vehicle_data.cmd` and `extract_vehicle_metadata.cmd` read the vehicle definitions
  out of your game files (vicerpf, read only); NOTES.md has the presets, kits and how police versions were found.
  `src/vehpresets.cpp`: the preset natives (letilav0/VISE's reading of 1.0.2.1; the list, apply and parts natives
  checked in game). Lab: `vpresets [T]`, `vpreset HASH [T]`, `vitems [T]` and `vcreate myveh`. Dead ends, recorded so
  nobody repeats them: the creation block's +0x08 with a kit hash never finishes creating (the task is left pending),
  its +0x1C picks nothing, SET_VEHICLE_MOD_KIT on a made car is ignored, and parts outside the car's kit don't fit.
  `vehicleinfo.zmt`: a preset's parts are the qwords at +0x20 / +0x30 of its 0x90-byte entry, `(offset << 20) | n`,
  byte offsets into the part-hash pool (the pointer stored after the file's `0x4A` table entry); the span is exactly
  the preset's part count. `research/vehicles/classify_presets.py` lists every model's presets by kit and kind.
- `research/weather`: NOTES.md (how SET_WEATHER_TYPE's arguments work, read from the game's handler; rain and wind
  overrides), `extract_weather.cmd` (weather.xml and the weather timecycles from your game files) and
  `make_weather_types.py` (writes `src/weather_types.inc`). `src/weather.cpp` replaces the weather code in world.cpp.
  Lab: `weather NAME`, `wstate [TAG]`, `wnormal`, `wsnow LEVEL`, `wlevel X`, `wrain X`, `wdump`, `tcmod NAME [SECONDS]`,
  `tcclear`, `date D M Y`; the weather and snow test files in research/weather.
- `lab.run`: `tpg X Y [Z]` (the menu's landing), `loc ID|NAME` (a Locations teleport) and `tpcheck [CATEGORY] [FIRST]
  [COUNT]`, which teleports to every place of a category (`tpcheck nature`: the 140 Nature & Landmarks places), stands
  1.5 s at each and logs `tpcheck:` lines (landed / water / no ground / sank, time) and a summary in ViceHook.log.
- `tests/sim`: `KEROSENE_SIM_TP=1` runs the teleports against simulated terrain (hills to 212 m, a river, the sea, a
  place off the map) and pessimistic collision streaming (only around the player, only near the ground's height): every
  one of the 1,416 places lands and holds. The main run's bookmark and waypoint checks run again (the bookmark row
  moved in 0.8.0).

## 0.9.1-alpha (2026-12-06)

Fixed
- **Everything happened twice: two cars per spawn, a doubled start-up, every notification twice** (issues #8 and #9,
  reported under larp). ViceHook.log showed two complete copies of Kerosene's code in the game, each acting on the
  same key: the start-up twice in one frame, and two spawns interleaving, each searching for the game's TLS slot
  (one copy does that once). Two copies of the plugin can get in through a second `.asi` built from Kerosene (renamed
  or repackaged), ViceHook loaded twice, or a copy left behind by a hot reload. Now only one copy of Kerosene runs a
  game: copies elect one through shared memory named after the game's process, any other 0.9.1+ copy waits and does
  nothing, and a copy older than 0.9.1 (or a build made from one) in the mods folder has its scripts stopped, with a
  notification naming its file so you can remove it. ViceHook loaded twice is reported the same way. Each of
  Kerosene's two scripts also runs only once per copy, even if the host starts it twice.
  Menu Settings > Diagnostics > **One Copy Check** shows the state.
- **Spawned cars exploding, jumping, sinking or vanishing** (#8): with you sitting in your last car, the next one was
  made 5 m ahead of *you*, only ~2.5 m from that car's front, so the two overlapped and blew up. (An early 0.9.1 test
  build made the new car in the old one's place; getting you out took the game more than a frame, so the old car was
  still there and the new one was pushed up and through the ground.) Now every spot is found right before the
  vehicle is made, clear of the footprints (the game's model dimensions) of everything there at that moment, your own
  car and traffic included; nothing is made where it would overlap, and nothing is made on ground above you (a slope,
  a roof over a tunnel). Its height comes from the model's own size and the ground there. A vehicle that still sinks
  through the ground in its first second is put back.
- **Despawn Previous is a hard limit** (on by default): one spawned vehicle at a time. Spawned vehicles you aren't in
  are deleted *before* the next one is made. The one you're in is never deleted from under you: it's held still (so it
  can't roll into the new one), the new one appears just ahead of it, you're moved in with your speed kept, and the
  old one is deleted that same moment. Clicking a second car while the first is still coming makes one car.
- **Bodyguards shooting you** (#10). Five ways it happened, all closed:
  - *Police models can't be bodyguards.* Tested in game: a SWAT guard won't fight police (the game drops the order,
    and it wanders with its gun out), and when police come for you it goes after you, whatever group, law flags or
    combat profile it's given. Police status comes with the model in this game, as in GTA V and RDR2. So Kerosene no
    longer hires or recruits a police model: the **SWAT (Armored)** and **SWAT (Light)** presets are gone, and a ped
    the game makes as police (or a cop you try to recruit) is turned away with a notification. Every guard also has
    its law flags cleared and its home group set to yours, so the game can't move it back to COP or SECURITY, and the
    arrest and execute combat settings are off (research/bodyguards/POLICE.md).
  - *Hitting a guard set the squad on you.* A punch, a stray shot or your car counted as an attack, and the guard and
    every guard beside it fought back. Nothing on your side can hurt a guard now (you included), so there's nothing
    to answer, and squad crossfire no longer hurts guards either.
  - *Two copies of Kerosene* (above) meant two squads, each a stranger to the other: once anyone fired, they shot it
    out around you. Beyond the one-copy fix, nobody in your ped group is ever a foe now, and nobody in your
    relationship group (your story partner, say) becomes one for shooting at someone else.
  - *Standing in their line of fire.* Guards stand still to shoot, from slots behind you, so with an attacker in front
    of you they fired through you. They now hold fire while a friend is in the way (the game's swept-sphere friendly
    check), and a guard with you within 0.9 m of its shot, or that just hit you, steps 2.2 m aside and fights on.
  - *A recruited attacker* stayed on the squad's foe list (forever after an Attack order), so the squad kept shooting
    your new guard. Recruiting someone now takes them off the list.
  If the game still turns a guard on you (it's after you and firing, or firing your way with no foe in front of it,
  or fighting or hurting you), it's taken off you within half a second: its fight dropped, it forgets you and who
  hurt it. One that turns 3 times in 30 s is sent away ("... kept turning on you: sent away").
- **The menu key toggled larp's first-person view** (#5). Under larp Kerosene's automatic menu key was F7, which larp
  4.3 and later (larp-amd included) also uses for its own first-person view: every press opened the menu and switched
  the camera, larp saved the view so the next launch started in first person, and Kerosene's First Person couldn't
  turn it back off while larp held it. larp's keys were read from its source: F6 lets the mouse go (mouse and
  keyboard mode), F7 first person, F9 its panel, F10 its settings (GIMZZY's build also F2). The automatic keys under
  larp are now **F5** menu, F8 clean recording, **F4** Ghost Observer, F11 noclip and **F12** First Person, and larp's
  keys can't be picked as hotkeys any more (the 0.8.1 notes said F9 / F10 couldn't, but they could, with a warning).
  A saved hotkey that is one of larp's goes back to automatic once, with a notification naming the new key; an
  automatic key that you gave to another hotkey moves to a free one, so two hotkeys never share a key. Stuck in first
  person from before: press F7 once, or switch it off in larp's F10 menu (`release/INSTALL-larp.txt`).
- **Duplicate log lines**: the start-up wrote two lines (`loaded` and `ready`), First Person wrote its warnings twice,
  and a custom theme logged `theme: ... applied` every time the menu opened. One line each now.

Added
- **Vehicle Spawner > Placement**: *Beside You* (the nearest clear spot ahead of you, then beside and behind you, side by
  side like a car park, all facing your way) or *On the Road* (EXP: lined up nose to tail on the nearest road, facing
  the traffic, from the game's own road nodes; falls back to Beside You).
- **Vehicle Spawner > Spawn Limit** (Despawn Previous off; 20 by default): spawning one more removes the oldest, never
  the one you're in. **Delete All Spawned** removes every vehicle the spawner made.
- Lab command `vplace [MODEL]`: the model's size, the nearest road node and the spot a spawn would take, without
  making anything (to check GET_MODEL_DIMENSIONS and GET_CLOSEST_VEHICLE_NODE_WITH_HEADING in game).

Developer notes
- New `src/instance.cpp` (the one-copy election). `jobs::post` returns false when the queue is full; `util::toast`
  shows a notification without a log line (for events that already have their own line).
- The simulator now starts the plugin twice at boot, and checks one start-up, the hard limit (the car you sat in
  held still, then removed), two quick clicks, a vehicle that sinks being put back, seven vehicles kept without any
  overlap, and, over the whole run, that no log line or notification appears twice in one frame.
- Bodyguards: lab `bg trace on` logs each guard's fight every 2 s (`bg fight:` our target, the game's target from
  `GET_CURRENT_TARGET_FOR_PED`, firing, in that fight, can see it); each hire logs the ped's group before and after.
  New engine calls `ped::currentTarget`, `ped::forgetTarget` (`_REMOVE_TARGET`), `ped::facing`, `ped::canSee`,
  `ped::homeSide`. Bodyguards: new engine calls `ped::stripLaw` (`_SET_PED_LAW_BEHAVIOUR`, guide name in VI; RDR2 documents its int as
  the CLawBehavior flag bits), `ped::setHomeSide` (`SET_PED_RELATIONSHIP_GROUP_DEFAULT_HASH`) and
  `entity::shieldFrom` (`SET_ENTITY_CAN_BE_DAMAGED_BY_RELATIONSHIP_GROUP`), applied by `makeOurs` on hire, recruit,
  reload, every 2 s and on every turn. Three combat settings added from the game's own enum (`CanArrest` 13, `CanExecuteTarget` 22,
  `UseSweptSphereFriendlyBlockingDetection` 113; tools/re/combat). A guard turning on you is logged as
  `bodyguards: NAME turned on you (fighting you, hurt you, target, side, yours): put back on your side`, and `bg state`
  shows each guard's turns and step-asides. The simulator now fakes combat, damage and relationship groups and checks
  issue #10: law flags cleared and home group set on hire, put right again after the game resets them, a hit on a guard answered by nobody, a turned guard taken off you, one odd reading ignored, a repeat turner sent away, your partner never a
  foe, a guard with you in its line stepping aside, a stray round not counted as turning.
- The simulator can run as larp (`KEROSENE_SIM_LAYER=larp`, or `larp-migrate` with an old `settings.ini`): the
  start line names F5 (or F4 when F5 is your First Person), F7 doesn't open the menu, and a saved F7 is moved off.
- Each spawn logs where it was made, whether the ground there was found, what was removed and whether you got in:
  `spawn "NAME": made at (x, y, z) heading h, ground found at z, N earlier removed, you're in it`.

## 0.9.0-alpha (2026-12-06)

Added
- **First Person** (Player, F5): the game's own built-in first-person view, optionally in vehicles. A fifth hotkey.
- **Add Cash / Set Cash** (up to the game's $20,000 wallet limit) and **Add BuckMe** (bank, up to $999,999,999), EXP.
  The game's own cash display catches up after your next purchase; you need at least $1 in your wallet.
- **Game Minimap Blips** (Visuals > Radar, EXP): the peds and vehicles around you as the game's own blips, nine kinds
  (people, police, hostile, bodyguards, dead, vehicles, police / hostile vehicles, wrecks), each with its own look.
- **Loadouts** (Weapons): presets, your own saved loadouts and a builder for the 2 long guns, 2 handguns, melee and
  throwable you carry, swapped without dropping anything.
- **Verified support for larp-amd and Ocean Drive**, with the existing downloads: larp-amd takes the larp zip, Ocean
  Drive the VIctory zip (it loads mods from `%LOCALAPPDATA%\victory\mods`). Under Ocean Drive, PlayStation pads need
  DS4Windows or Steam Input.

Fixed
- **Clear Area works** (World): it did nothing before. It now removes the peds and vehicles around you itself (also
  what you spawned), keeping you, your bodyguards, your passengers and your current and last vehicle. New: **Clear
  What**, **Keep Area Clear**, and **Spare Story Missions** (EXP) so it can't break a mission.
- **World**: Freeze and Riot reach the whole radius and leave your bodyguards alone; Turn Everything Off also resets
  densities, Peds Flee, No Random Police and Gravity. Those four are now marked EXP (not yet checked in game).
- **Weapons**: no more melee weapons thrown out in a loop, and picking a weapon no longer drops the one it replaces.

Changed
- A smoother menu: far fewer full-screen repaints (steady snow, no pulsing glow, lighter gradients).
  **Menu Settings > Snow** turns the snow off.
- `LICENSE` names ACDevkit and the Kerosene contributors; the README credits every third-party source.

Removed
- **Give All Weapons** and **Give All <category>** (replaced by Loadouts), and the Christmas lights around the menu
  (the Christmas theme keeps its banner, snow and candy cane).

Known limits
- Set BuckMe is greyed out (the bank screens showed double); vehicle paint and parts stay N/A.
- Clear Area's Spare Story Missions check and the game's own `CLEAR_AREA` flags aren't confirmed in game yet.

How each feature works, with the research behind it: `research\*\NOTES.md`.

## 0.8.1-alpha (2026-12-05)

Added
- **Runs under larp (listed as CNF on leaderboards).** larp is another Windows layer for the Xbox Series files. It
  maps the game the same way VIctory does (as `larp-image-*`), but it has no mods folder, so it gets its own
  download: **`Kerosene-0.8.1-alpha-larp.zip`**, the same build laid out like larp's folder, with a small loader,
  `bin\xinput1_4.dll`. `larp.exe` loads that DLL at start, and Windows takes the copy in larp's `bin` folder first;
  it passes every controller call on to Windows' own `xinput1_4.dll` unchanged and loads `ViceHook.dll` from
  `mods` in larp's folder. Install: copy the zip's `bin` and `mods` folders into larp's folder (its `INSTALL.txt`).
  The other download is now named for who it's for, `Kerosene-0.8.1-alpha-victory-darner.zip` (VIctory, foxhound,
  darner; contents as before). Tested in game: the menu,
  controller, noclip, Ghost Observer, the freecam, spawning and driving work.
- **Also works on GIMZZY's larp build** (a fork of larp with its own fixes, mouse-and-keyboard play and a `play.cmd`
  menu), with the same larp zip and nothing changed: it still runs `bin\larp.exe`, imports `xinput1_4.dll` and maps
  the game as `larp-image-*`. Tested after release: menu, controller and keyboard. Copy only the zip's `bin` and
  `mods`; another larp's `bin` copied over it replaces GIMZZY's own `larp.exe` and scripts.
- **Automatic hotkeys for larp.** Kerosene knows larp by its program's name. larp uses F9 (its performance panel)
  and F10 (its settings menu), so there the automatic keys are F7 menu, F8 clean recording, **F6** Ghost Observer and
  F11 noclip, and F9 / F10 can't be picked as hotkeys. Menu Settings > Hotkeys > Emulator says "larp (CNF)".

Fixed
- **PlayStation and other pads that the game sees but XInput doesn't now work in the menu, noclip and the
  freecam.** Under larp a DualSense drove the game but not Kerosene: larp reads controllers through SDL 3, and
  ViceHook and Kerosene only read XInput. ViceHook now also reads the layer's SDL 3 gamepads, merges them with any
  XInput pads (cross is A, circle B), keeps the d-pad, A and B from the game while the menu is open, and gives
  plugins the merged pad (`getPadState`). Noclip and the freecam read sticks and triggers through it, falling back
  to XInput under an older ViceHook, and now read all four XInput slots instead of only the first connected one.
  Under VIctory and darner nothing changes for Xbox pads, DS4Windows or Steam Input.

Changed
- **ViceHook.dll in the zip is built from the `larp-support` branch** of
  [ACDevkit/vicehook](https://github.com/ACDevkit/vicehook/tree/larp-support): upstream 0.3.2 (which merged the
  darner support and finds the game by its PDB name), plus larp support, the SDL 3 pads and two precautions: its
  overlay now draws in software instead of on the GPU (a hardware target read every repaint back from the GPU, 33 MB
  a frame at 4K while a menu or the ESP is drawn), and it forgets SDL's gamepads once SDL shuts down on exit. It
  reports 0.3.2 (the version is the upstream author's to set). Same exports as before plus `getPadState`, so older
  plugins load unchanged.
- **`release.bat` makes both zips** from one build, each with its own install guide (`release\INSTALL.txt`,
  `release\INSTALL-larp.txt`). No `.sha256` files any more: it prints each zip's SHA-256, and GitHub lists it beside
  every release file.
- **Known larp issue (not Kerosene):** larp can stop with "GPU device removed" (exit 0x887A0005) after a while.
  Its log shows its own GPU work failing, with nothing from ViceHook or Kerosene at that moment. The fix is the
  NVIDIA driver setting 0x001abc0f (GIMZZY's `play.cmd` offers to set it; for plain larp, the CNF announcement has the
  NVIDIA Profile Inspector steps); if larp's F9 panel shows video memory full, lower `stream_budget` in its
  `options.ini`. Details in `research\larp\NOTES.md`.

## 0.8.0-alpha (2026-12-05)

Added
- **Visuals: ESP, waypoint marker, crosshair, radar and info panel.** Main menu > Visuals. You choose what is drawn,
  never everything at once:
  - **Ped ESP:** pick the types (police & law, gangs, civilians & workers, animals, story characters, other peds,
    your bodyguards), only hostile, include dead, include peds in vehicles, a max distance (10-500 m) and a max count
    (the nearest 1-64). Per element: full or corner box, type and distance on one label, model name, health bar,
    dotted tracer, head dot. Hostile peds (fighting you) switch to their own colour, and off-screen ones show as a
    marker at the screen edge pointing toward them. Any ped the game says isn't human counts as an animal, so
    pigeons and other birds missing from `peds.txt` follow the Animals switch.
  - **Finding what's around you:** the game keeps only about 16 peds in your own nearby list, so the scan spreads
    through the nearby lists of the live, human peds it finds (6 a scan, in turn), keeping everything that still
    exists and is in range. The count and distance settings are what limit the ESP, up to what the game has loaded
    (a few hundred metres). Visuals wait until you've been in control for 10 seconds after loading, respawning or
    switching character before they scan or draw.
  - **Vehicle ESP:** cars, bikes, aircraft, boats, emergency, trailers & trains, each on or off; max distance and
    count; box (sized by the kind of vehicle and turned with it), name, distance, health bar, tracer.
  - **Waypoint Marker:** your map waypoint in the world with its distance, and an edge marker when it's off screen.
  - **Crosshair:** dot, cross, cross + dot, T-shape or square; size, thickness, gap, outline, colour; Only When
    Aiming (EXP).
  - **Radar:** a square radar in any corner, three sizes, 50-400 m range, turning with the camera or north up,
    showing peds and vehicles (with the ESP filters and colours) and the waypoint.
  - **Info Panel:** coordinates, heading with compass, speed (mph or km/h), game time, FPS, wanted level (EXP),
    nearby counts; stacks with the radar when they share a corner.
  - **Colours & Style:** a colour per ped type, hostile, vehicles, waypoint, crosshair and radar (theme accent plus
    ten colours); text size, line thickness, opacity, outlines, fade with distance, tracer origin.
  - **Recording & Capture:** **Hide From Capture (EXP)** asks Windows to leave ViceHook's overlay window out of
    screen capture: you see the menu and visuals, while display capture, screen recordings, screenshots and screen
    sharing don't (Windows 10 2004 or later; the row shows Hidden / Refused / Waiting). OBS Game Capture never
    records Kerosene anyway, since ViceHook draws in its own window on top of the game. Visuals hide in Clean
    Recording Mode like everything else, unless Show In Clean Mode is on.
  Every setting is kept in `settings.ini` (`vis_*`). Turn Everything Off and Unload switch the visuals and Hide From
  Capture off. Built on the engine layer (`src/visuals.cpp`, the third feature on it) from calls already proven in
  game (screen projection, the nearby ped and vehicle scan, health, combat state, the waypoint and the rendered
  camera). The engine gained `world::nearbyVehicles`, `world::pedsNear`, `world::vehiclesNear`,
  `world::waypoint`, `world::clock`, `world::playerAiming`,
  `entity::maxHealth`, `ped::isHuman` and a `screen` part (`project`, `cameraPosition`, `cameraYaw`).
- **Speedometer.** Vehicle Options > Speedometer: your vehicle's speed on screen while you drive, in mph, km/h or
  m/s, bottom right, bottom centre or top right, with the peak speed in the current vehicle (Reset Peak Speed starts
  it again, for testing top speed changes). It shows the game's own speed, lightly smoothed. Speed Check sets it
  beside the speed measured from how far the vehicle moved, and ViceHook.log gets one averaged comparison per vehicle
  ("speedometer check"). If the game's speed ever reads 0 while you're moving, it switches to the measured speed.
  Hidden in clean recording mode. Built on the engine layer (`src/speedometer.cpp`), the second feature after
  Bodyguards.
- **Noclip.** Player > Noclip (hotkey F11, changeable in Menu Settings > Hotkeys): fly through walls, ground and
  everything else, FiveM-style. Unlike the freecam it really moves you: the camera follows as normal, you turn
  see-through, and switching it off releases you right where you are. In a vehicle the vehicle comes with you and
  turns see-through too. WASD moves where the camera looks, Space/E up, Ctrl/Q down, Shift fast, Alt slow; pad left
  stick and triggers. Noclip Speed and Noclip Transparency are remembered in `settings.ini`. You stay invincible until
  you land after switching it off, so a high exit can't kill you. Teleports and bookmarks work while flying. Turning
  the freecam or Ghost Observer on switches noclip off, and a hot reload during noclip gives back collision and
  movement (`src/noclip.cpp`).
- **Locations: teleport to 1,414 named places.** Main menu > Locations (also on Teleport & Bookmarks): search by
  name, street or area; Nearest to You (the 40 closest, with distances); Recent; By Region (Vice City and Vice Beach
  by district, every town, the counties, the keys and islands); By Category (hotels, food & drink, shops, gas
  stations, transport, emergency & government, entertainment, nature & landmarks, homes, industrial, services);
  and Interiors (192 buildings with an interior). You're dropped onto the ground once it has loaded, like the
  waypoint teleport, and Undo Last Teleport takes you back. Positions come from the GTA VI Landmarks Data
  (CC BY 4.0, gtadb.org and contributors) and are community-placed, so they're approximate: if you land off, go to
  the right spot and use **Fix Last Location**. That saves the exact spot with its height (`locations_fixes.txt`)
  and recalibrates every other place (one fix shifts the whole map, two or more far apart also correct scale and
  rotation). Places the mappers mark as unconfirmed, closed or demolished say so. `locations.txt` is plain text:
  add your own places in the same format. 36 names from the list have no map position yet and aren't included.
- **Custom themes, the start of Kerosene's UGC.** Drop a `.ini` file in `Kerosene\themes` and it shows up in Menu
  Settings > Accent Color under the built-in themes; it's found as soon as you open the menu (or Reload Themes). One
  file controls every colour of the menu (banner, bars, panel, rows, text, toggles, badges, selection), its sizes
  (banner, bars, rows, text, rows visible), PNG images (logo, banner, background, selected row, description,
  footer), a frame and glow around the whole menu, and on/off switches (snow, lights, candy cane, stripes, site and
  version text, page-title images). Start from a built-in theme with `base =`, set only what you want to change.
  Saving the file applies it in game within a second. Custom themes are remembered by file name. `themes\README.txt`
  lists every key; `themes\midnight_gold.ini` is a working example.
- **Cash display (read only, EXP).** Player > Cash shows your story character's wallet, the cash on the HUD, read
  from the game's inventory twice a second ("n/a" while it can't be read). Read only: nothing a plugin can call
  writes the wallet (see Unlimited cash below). Needs Experimental Options on.
- **A Noclip hotkey.** Menu Settings > Hotkeys now lists four hotkeys (Menu, Clean Recording Mode, Ghost Observer, Noclip). The new one
  defaults to F11 under both VIctory and darner (`noclip_key` in `settings.ini`); Turn Everything Off and Unload
  also switch noclip off. Reload Themes sits under Accent Color.
- Lab (developers only): `native ID veh` pushes your vehicle as the first argument, like `me` does for your ped.
- Lab (developers only), for the cash research: `tree ITEM [SLOT] [OUT]` writes to a named file, `wallet` reads the
  story wallet (its GUID and balance, the same reader as Player > Cash), and `money [N]` reads or sets the ped's
  carried-cash field. `tools\re\invdiff.py` compares two `tree` snapshots (what was added, removed or changed).
- Lab (developers only), for the map research: `fow HASH [R] [STEP]` sends fog reveals over a square around you on
  one fog map, `fowreset HASH` resets that map (see Reveal Map below).

Removed
- **The lab's memory-scan commands are gone.** `walletfind`, `walletfind2`, `walletset`, `walletset2` and `statscan`
  froze or crashed the game every time. Their code is kept, not built, in `research\cash\lab_memscan_archive.cpp.txt`
  so the approach and offsets aren't lost.

Fixed
- **Black screen and crashes on load with visuals on.** `GET_CLOSEST_VEHICLE` faults (0xC0000005) while the world
  is still loading, and the game stayed on a black screen after the loading screen. The nearby ped and vehicle scans
  fell back to the `GET_CLOSEST_*` calls whenever the game's own list was empty (as it is during loading), and the
  first visuals build also probed with them. Now nothing calls them unless the game's list can't be read at all
  (this also covers World's Freeze Traffic and the NPC Inspector), and visuals wait 10 seconds after loading.
- **The simulator builds again** (`tests/sim/run_sim.sh`): the Pricedown title loader opened its file with an
  MSVC-only wide-path stream (now `util::readLines`, same behaviour in game), and the shim was missing `MoveFileW`.
  13 of its 82 checks fail (bookmarks, waypoint, Mission, Menu Settings navigation); they fail the same way without
  this release's new rows and are still to be looked at.
- **Noclip now moves from the menu toggle too.** Movement was only read while the menu was closed, so switching noclip
  on in Player and then flying with the menu still open did nothing; the F11 hotkey worked. Input is now read
  whenever you aren't typing into a text box. Movement itself now goes through the game's normal set-position call,
  which is what lets you actually move (the earlier no-offset call left you stuck, just see-through).

Changed
- **ViceHook.dll in the zip is the current `darner-support` build** (commit `d5786dc` of
  [ACDevkit/vicehook](https://github.com/ACDevkit/vicehook), the branch behind upstream pull request #3). After the
  upstream review it keeps programs with more than 64 imports when it looks for the game's TLS slot, and it reports
  version 0.3.0 again (the 0.3.1 bump was dropped), so the docs and the website say 0.3.0 now. Same 22 exports;
  nothing in Kerosene changes.
- **Top Speed Boost and Max Performance are confirmed in game** and no longer experimental: the EXP badge is gone,
  and turning Experimental Options off no longer stops Top Speed Boost being applied when you get into a vehicle.
  Checked with the new speedometer's peak speed.
- **Custom paint, liveries and part upgrades stay N/A, now with the reason.** Traced and tested in game
  (the mod shop under VIctory and darner): the game has no GTA V-style colour setter. Paint and parts are
  item-database items that the shop's own script fits, and a slot / fit / remove call from a plugin runs without a
  fault but does nothing outside the shop; the paint call takes a data block whose contents aren't known. Wardrobe
  clothing has the same limit (the game applies it through the closet / shop sequence). The Vehicle Options rows
  say this. They're blocked until the shop's script can be driven or those natives get names and signatures.
- **Unlimited cash stays N/A, with what was found.** The balance is easy to read and impossible to set from a plugin.
  The story wallet is inventory item `7C407083` (slot `F8248DC6`) in the active character's tree; its quantity is
  the cash (2,959 on screen = 2,959 in the item), and `INVENTORY_GET_INVENTORY_ITEM` reads it. The ped's own money
  field (`SET_PED_MONEY`) is a separate 16-bit carried-cash value that never reaches the wallet (999999 reads back
  as 16959). Shop purchases debit the wallet and add the item through the game's own transaction natives
  (opaque handles and data blocks), not through any named inventory write, so there is no call to copy. The stat
  natives (`STAT_ID_*`) don't take a plain name hash: the probe faulted and froze the game, so `statscan` was removed.
  Searching the game's memory for the record found only the probe's own stack copy, and the wider search froze
  and then crashed the game, so that route is dropped. A register-robbery trace found the loot amounts (the game passes 450, 300, 110 and 15 to one native, which add up to the
  875 you were paid), but replaying those calls from a plugin paid nothing extra, and a second trace found no call that
  carries the payout.
  Details in `research\cash\NOTES.md`. The read-only balance is in this build (Player > Cash).
- **Reveal Map is N/A, with what was tried.** World > Reveal Map says why. In GTA VI the fog-of-war reveal native
  (`SET_MINIMAP_FOW_REVEAL_COORDINATE`) takes a fog-map hash as well as the point, and none tried (0, `world`,
  `leonida`, `MAP_WORLD`, in several fogged places) cleared any of the pause map's fog. A 30-second count of every
  native the game's scripts call in free roam found no fog native at all, so the game clears the fog itself and its
  scripts can't tell us the hash. Details and next steps in `research\map\NOTES.md`.
- **Ped relationships and wanted tuning were looked at and aren't in 0.8.** Their natives are in the table but none
  is verified in GTA VI, and the same free-roam count showed the game's scripts never call them, while they call the
  law-incident natives (`IS_LAW_INCIDENT_ACTIVE`, `IS_INCIDENT_VALID`, `_GET_CRIME_DISPATCH_TYPE_FOR_PLAYER`) dozens
  of times a second. Nothing was built; the first tests to run are in `research\relationships\NOTES.md`.

## 0.7.0-alpha (2026-12-04)

The first public alpha. Plays exactly like 0.6.8, which was checked in game under VIctory and darner.

Added
- **One zip to install.** `Kerosene-0.7.0-alpha.zip` from GitHub Releases: copy what's in its `mods` folder into
  your emulator's mods folder. It includes ViceHook 0.3.1 (darner support), so there's nothing else to get.
  `INSTALL.txt` in the zip walks through it for VIctory, foxhound and darner.
- **One-click build.** The ViceHook SDK now ships in `sdk\vicehook`, and `build.bat` finds Visual Studio by
  itself (2022 or newer, or the Build Tools): double-click it and you get `build\Kerosene.asi`. `release.bat`
  builds and packs the release zip.

Changed
- README: install for every emulator, building, and what's known not to work yet.
- Lab (developers only): `tree ITEM [SLOT]`, and `put` takes an equip reason, for the wardrobe research.
  The menu's own wardrobe calls are unchanged.
- The data scripts in `tools\re` take their input and output paths instead of fixed ones.

## 0.6.8-alpha (2026-12-03)

Added
- **Runs on darner too.** Kerosene works under darner as well as VIctory/foxhound, through ViceHook 0.3.1
  (built from `vicehook-main`): it now finds the game under darner and finds the game's script slot itself
  instead of assuming VIctory's. Install for darner: copy `install\darner-mods` into `%LOCALAPPDATA%\darner\mods`.
- **kerosene.gg** in the menu header, bottom left: two-tone with a soft glow, on every theme.
- **Hotkeys you can change.** Menu Settings > Hotkeys: press a row, then the new key (Esc cancels). Also in
  `settings.ini` as `menu_key`, `clean_key` and `ghost_key` (a key name, or `auto`). Automatic keys are F7 / F8 / F9
  under VIctory and F6 / F10 / F9 under darner, whose own F7 and F8 flush video memory (a stutter). Two hotkeys
  can't share a key, and a key darner uses is flagged when you pick it. The footer, the start message and the
  freecam bar show the keys in use.

Removed
- The "Holiday Edition" label in the header. The Christmas theme keeps its snow, lights and colours.

## 0.6.7-alpha (2026-12-03)

Changed
- **Ready for game and hook updates.** Kerosene now has an engine layer between its features and ViceHook.
  Features ask for things in plain terms (fight this ped, follow me), and one file turns that into ViceHook calls.
  Numbers that belong to one game build (combat settings, health rules) live in a per-build table that is picked
  when the game starts. A game update means a new table; a new hook means rewriting one file. Bodyguards is the
  first feature on it, and plays exactly as in 0.6.6. The rest move over one at a time (`src/ENGINE.md`).
- **The game build in `bg state`:** it shows the build and whether Kerosene has a table for it.

## 0.6.6-alpha (2026-12-03)

Fixed
- **Bodyguards running from a fight.** The cause was found in the game's own data: the security outfits use the game's
  "guard" combat profile, which gives up and flees once it's outnumbered and has a 30% chance to run as the last one
  standing. The settings meant to turn that off were GTA V's numbers, which point at unrelated settings in this game.
  The squad now gets this game's real ones: never flee, always fight, no cover, no charging or chasing, no backing
  away, no flinching from hits. They stand by you and shoot back, whatever arrives.
- **No more freezing or popping.** The 0.6.5 hold (pinning them in place every frame) and the mid-fight pull-back
  are gone. If you move off during a fight, a guard runs back to its spot beside you and starts shooting again.
  Keep Up still brings a guard back after you teleport, but only once the shooting is over.

## 0.6.5-alpha (2026-12-03)

Fixed
- **Bodyguards bolting when more cops arrive.** The combat task runs once it decides the squad is outnumbered, and putting them back on a timer turned that into a loop. During a fight they are now held in place every frame and keep shooting. They are not pulled back again until the fight is over.

## 0.6.4-alpha (2026-12-03)

Fixed
- **Bodyguards running off and popping back.** Under fire they were yanked to the slot every couple of seconds, which looked like they were respawning. They now stay and shoot. Invincible guards no longer flinch or ragdoll from the rounds. The squad splits across everyone shooting you, including people farther out, and does not chase them down the street.

## 0.6.3-alpha (2026-12-03)

Changed
- **Bodyguards stay in formation.** They follow their slot and get put back beside you if they pass 8 m. They shoot anyone on you, but they don't chase, take cover, or flank off down the street. A direct Attack order can take them out to 25 m.

Fixed
- **Twitching in place during a big fight.** Under heavy fire the game leaves them flagged as fleeing, and the squad was clearing and re-giving their task several times a second. They now keep one task until it actually stops.

## 0.6.2-alpha (2026-12-03)

Added
- **Ped Spawner**, the first item on the Peds page. Every ped in the list, in the same categories as the model changer (story characters, police, gangs, animals, and the rest), plus search and spawn-by-name. The ped appears on the ground in front of you and stays until you delete it. Despawn Previous, Delete Last Spawned and Delete All Spawned clean up the ones this spawner made.

Changed
- **Ped & Clothing is now Peds.** Clothing lives in Wardrobe. This page is the spawner, the model changer and the story characters.

## 0.6.1-alpha (2026-12-03)

Changed
- **Bodyguards stay with you.** They follow in formation until someone shoots or fights you or them. Then the whole squad takes every attacker, and they fall back in when it's over. They no longer run from gunfire, and a downed ped no longer keeps them locked in the fight.

## 0.6.0-alpha (2026-12-03)

Added
- **Bodyguards** (main menu, after NPC Inspector). Hire up to 7 guards from 10 types (Private Security, SWAT, Elite Coast Guard, Penthouse Security, Bouncers, Guardia, Hitman, and others), pick their weapons and toughness (Normal, Tough, Tank, Invincible), spawn a squad or one at a time, or recruit the ped you aimed at.
  - They walk in formation behind you, defend you from anyone fighting you (spread across the attackers rather than all on one), and back up your shots.
  - They ride in your vehicle (truck beds and outside seats included) and get out when you do.
  - Guards left far behind (a teleport, a long sprint) catch up once you're on the ground.
  - They survive a plugin reload.
  - Orders: Attack Aimed Target, Follow Me, Hold Position (experimental), Bring Guards to Me, Dismiss All. Each guard's health and distance shows on the page.
  - The game sometimes takes away the player's group (seen after a police chase); guards then follow you on their own until it's back.
- **Undo Last Teleport** (Teleport, right under Teleport to Waypoint). Puts you back where you stood before your last teleport, held in place until the ground loads. It remembers 10 teleports: waypoint, bookmarks, map spots, the teleport gun, Go to Ped and Move Player to Camera. The row shows how far back that is.

Changed
- **Aimed-ped actions remember your aim.** The menu takes over the controls while it's open, so Select Aimed Ped, Recruit Aimed Ped and Attack Aimed Target use the last ped you aimed at in the past 20 seconds.

## 0.5.1-alpha (2026-12-03)

Removed
- **Ped & Clothing > Clothing & Hair.** It only cycled numbered ped models and didn't change clothes. Jason and Lucia's clothing, hair and cosmetics stay in Wardrobe. Swapping another ped's outfit variant stays on NPC Inspector > Next / Previous Outfit.

## 0.5.0-alpha (2026-12-02)

Changed
- **Renamed to Kerosene.** The plugin is now `Kerosene.asi`, its data folder `mods\Kerosene\`, log lines start with `[Kerosene]`, and the menu, notifications, docs and website say Kerosene. On its first load Kerosene renames an existing `mods\ViceVI\` folder to `mods\Kerosene\`, so settings, bookmarks and outfits carry over; delete the old `ViceVI.asi` so the two don't both load.
- **New banner.** The menu header shows the Kerosene wordmark (`Kerosene\banner.png`); its proportions are read from the file. The drawn fallback says KEROSENE. The website uses the new banner and the Kerosene "K" as its icon. Source art is in `art\`.

## 0.4.2-alpha (2026-12-02)

Added
- **Christmas (Limited) theme**, the default for the holidays: candy red and pine green accents, a red-to-pine banner with falling snow and a snow cap, a gold "HOLIDAY EDITION" tag, a candy-cane stripe on the title bar, and a string of C9-style bulbs around the whole menu: glass bulbs on green sockets pointing outward, a twisted cord drooping between them, a soft glow per bulb, and a few bulbs fading out and back on their own timers. The light sprites ship in `ViceVI\xmas\` (made by `tools\make_xmas_sprites.py`); without them the menu just skips the lights. Existing installs switch to it once; picking another theme in Menu Settings > Accent Color sticks. All earlier themes are unchanged.

- **Pricedown headings.** Page titles (and the holiday tag) in the GTA Pricedown font with a black outline and drop shadow. ViceHook's overlay only draws Segoe UI, so the letters are images in `ViceVI\pricedown\` (made by `tools\make_pricedown_glyphs.py` from an installed Pricedown); rows stay in Segoe UI for readability. Menu Settings > Pricedown Headings turns it off.

Known issues
- **Wardrobe changes don't show.** The 0.4.1 rebuild doesn't apply the inventory: the respawn restores the character's saved look and puts them at their current spawn point (a teleport). The game applies clothing through its closet and shop animation sequence, which a plugin can't drive yet.

## 0.4.1-alpha (2026-12-02)

Fixed
- **Wardrobe equip and remove.** Choosing a piece only flipped the inventory "worn" flag, so the character's look never changed, and anything not already owned was refused. Putting a piece on now adds it when the game accepts the item, takes the previous piece in that category off, clears a mission outfit that was covering the wardrobe (the prison jumpsuit and similar; the first one is kept), and respawns that story character in place so the clothes are actually built. Taking a piece off, Take Off Everything, and saved outfits use the same rebuild. Restore Story Outfit puts the mission outfit back.

## 0.4.0-alpha (2026-12-02)

Added
- **Weapons menu.** Every weapon in the game by its in-game name (113 real weapons out of 289 entries in the
  game's weapon text table), sorted into Pistols, Revolvers, SMGs, Assault Rifles, Rifles, Machine Guns,
  Shotguns, Sniper Rifles, Heavy & Launchers, Throwables, Melee and Tools & Other. You can give one weapon, a whole
  category or everything. Weapons go into the story character's real inventory through
  VI_GIVE_ITEM_TO_PED_ASYNC, with full ammo, and the one you pick is equipped. Checked in the game: Klose K17,
  Kozlov KZ-59 and Arras Bullhead added to Jason.
  Ammo: Refill All, Infinite Ammo (keeps the weapon in your hands full), No Reload, Remove All Ammo.
  Bullets & Gun Modes: Explosive rounds (explosion type 0-80, size, sound), Incendiary, Teleport Gun, Delete
  Gun, Force Gun and One-Hit Kills. Effects land where the crosshair ray hits (checked: an explosion at the aim
  point). Explosive and incendiary rounds don't go off within 3 m of you.
  Also: Drop Current Weapon, and a readout of the weapon in your hands.
- **Wardrobe (Jason & Lucia).** Clothing, hair and cosmetics through the game's own wardrobe. Story characters
  keep their clothes as inventory items: character, then wardrobe (item 0x350BCC77), then each owned item in its
  category slot, with a "worn" flag. Vice VI reads that tree, so it knows exactly what the character is wearing
  (Wearing Now, with real names such as "Hinterland Logo T-Shirt (Faded Black)", "Shaggy Side Fringe" and
  "Ankle Cushion Logger Boots (Tan Suede)"). You can switch between owned items in 43 categories: 32 clothing
  categories (tops, shirts, hoodies, jackets, pants, shorts, skirts, dresses, shoes, socks, hats, helmets, masks,
  glasses, headphones, necklaces, watches, bracelets, rings, gloves, bags, body armor, outfits & uniforms...) and
  11 hair & body ones (hairstyles, hair colour, facial hair, brow colour, eyebrows, makeup, nails, tattoos,
  piercings, grills, chest hair). Taking items off works too. Outfits: save up to 5 per character, change back,
  or return to the original outfit (recorded the first time you open the Wardrobe). The full catalog (6,311
  items, with names and colours from the game's item database and English text tables) can be browsed with the
  "Wardrobe Items Only" toggle off. Search works in every category.
  Checked in the game at the inventory level: putting on and taking off change the worn flags (a top swaps the
  previous top out). **Not confirmed on screen yet:** in a test with Lucia in her prison jumpsuit, putting on
  owned outfit items set the worn flags but her look didn't change, so the game may apply wardrobe changes only
  at certain points (a character switch, a reload) or a story outfit may override them. Items the character
  doesn't own yet can't be added in this build: the item-giving native only knows weapons and tools, so those
  items stay listed but marked.
- **Animations.** 1,424 scenario animations from the game's scenario data, labelled from the clip dictionaries
  they play and grouped: Stand, Sit, Lean, Lying Down, Dance, Smoke & Drink, Phone & Camera, Workout, Work &
  Chores, Jason, Lucia, Buddies, Kneel & Squat, Cower, Props & Items, Vehicles, Swim and Animals. Play them on
  you, the nearest ped or everyone nearby, in place or anchored at your position, with or without the intro.
  Also Stop, Replay Last, Random and Search. Checked in the game: your ped plays the scenario
  (IS_PED_USING_ANY_SCENARIO true).

Changed
- Ped & Clothing > Clothing & Hair: the four "N/A" component sliders are gone; it now points to the Wardrobe for
  Jason and Lucia (other peds keep outfit variants).

Research notes
- Item catalog: pack/story000/story000.rpf/data/itemdatabase/catalog_sp.rpf/catalog_sp.zmt (PSIN). 27,114 items;
  clothing category 0xC2286F01, cosmetics 0xB9B40A57. Display names come from the localisation map (label types
  0x00DCA6E6 name, 0x73186832 colour/variant, 0x1E32A1BB short name) into text tables 464d680849abc702 and
  afc6c2d1dc907fec. Gender tags: 0xBA83522E men's, 0x207EC4AF women's.
- Inventory natives (checked): _INVENTORY_GET_INVENTORY_ID_FROM_PED, INVENTORY_GET_GUID_FROM_ITEMID (a null parent
  searches below the root), INVENTORY_GET_INVENTORY_ITEM (record: +0 GUID, +0x10 item, +0x14 parent GUID, +0x24
  slot, +0x28 worn, +0x38 child count), _INVENTORY_GET_INVENTORY_ITEM_CHILD, _INVENTORY_EQUIP_ITEM_WITH_GUID
  (asynchronous: returns a request id, and the worn flags update a few frames later). GUIDs are 16 bytes.
- VI_GIVE_ITEM_TO_PED_ASYNC finishes immediately for clothing: the item lookup at game+0x81790 only covers
  weapon and tool items.
- Scenario data: data/scenario/info/*.zmt (name hash at +8 of struct 0x4D378A77) and conditionalanims/*.zmt; clip
  dictionary names resolve from the public name list. PLAY_ENTITY_SCRIPTED_ANIM takes a reflection-driven script
  object (fields looked up by name hash), so single clips can't be played yet.

## 0.3.1-alpha (2026-12-02)

Checked in the running game with screenshots of the game window (developer lab, below).

Fixed
- **Model changer: "Jason goes invisible and nothing spawns".** Peds made by the game's async create come out
  invisible (IS_ENTITY_VISIBLE false until a script shows them). The changer moved your control and the camera
  into an invisible ped and hid Jason, so it looked like you vanished. Every ped Vice VI creates is now shown
  (model changer, NPC spawns, clones, outfit swaps), and the changer re-shows the new ped for 2 s in case the game
  hides it again. Seen on screen: Chester, a cop, Cs Mandy and others visible and walkable, phone camera working.
- **Model changer is now GTA V-style end to end:** the new ped is created just above you and put exactly where
  you were (same heading, same vehicle seat if you were driving or riding), at full health. Choosing your own
  story character's model just restores it. Your hidden story character follows you (25 m below, frozen, no
  collision) so the story system never parks it and Restore is instant; if the game drops it anyway, Restore
  gets it back from its persistent-character record (Jason 0x072B3FF4 / Lucia 0xD058819F, saved in state.ini).
  If the borrowed ped dies you're switched back to your story character after 2.5 s instead of soft-locking the
  death flow.
- **Run Speed did nothing.** SET_PED_MOVE_RATE_OVERRIDE drops any value above 1.15 (handler at game+0x4BE35C0),
  and the slider sent 1.1-3.0. On-foot speed in GTA VI comes from the animation: SET_ENTITY_VELOCITY is
  overwritten the next frame and warping the ped every frame stops it. Run Speed now sets the rate up to 1.15 and
  adds a small, speed-limited forward push while you walk, run or sprint on the ground. Measured: sprint peak
  6.8-7.1 m/s -> 8.0-8.4 m/s at 1.5x. The slider is 1.00-1.50x (older saved values are clamped).

Research notes
- SET_PLAYER_MODEL (0x895CEAF912BFC7FF) takes the full 64-bit model key in cell 1 and only queues a request
  (16-entry ring at game+0x6D31698); nothing applies it in free roam.
- 0xA0A1CFBB9A79C349 is the async story-character switch (persistent-character hash, task token), not a model change.
- CHANGE_PLAYER_PED (0x0AB768C90340657C) also switches to Lucia (VI_GET_SECONDARY_PLAYER_PED) with the camera; the
  story system then parks the inactive protagonist at (4000, 4000, 2500).

Added
- Developer lab (src/lab.cpp): write commands to `mods\ViceVI\lab.run` (state, shot, create, become, restore,
  run, tp...) and they run in the game; results in ViceHook.log, screenshots in `ViceVI\lab\`. Inert unless that
  file changes. In-game self test also checks that created peds and the new player ped are visible and that the
  camera follows.

## 0.3.0-alpha (2026-12-02)

Everything below was checked in the running game (in-game self test: 24 of 25 PASS; the miss is the
camera facing away during one projection check).

Fixed
- **Vehicle and ped spawning** ("no vehicle task type in this script program"). ViceHook finds the
  calling script program through the game's TLS slot 16; on this VIctory build the game's slot is 33, so
  ViceHook saw no program at all. Vice VI now finds the slot itself (the block whose script context and vtable
  lie in the game image and whose program has type ranges) and runs ViceHook's own creation sequence through
  it (src/spawn.cpp). ViceHook's spawn* stays as the fallback.
- **Model changer.** SET_PLAYER_MODEL is inert in this build. The native next to it in the code layout is
  CHANGE_PLAYER_PED (0x0AB768C90340657C): Vice VI creates a ped with the chosen model where you stand and
  moves your control into it. Your story character is hidden and kept, never deleted; "Restore Original
  Character" brings it back where you are. Its reference is saved in state.ini across reloads.
- **NPC scan.** GET_PED_NEARBY_PEDS / _VEHICLES write a pointer to the game's own array (references from
  qword 5, count at qword 2); the scan now reads it (was: ring sampling, at most 9 peds).
- **Clone and outfit swap** work (they used the broken ViceHook spawn).
- **Outfit cycling for character families:** it also walks the family (a_m_m_aa_bigshot_*) when there are no numbered siblings.

Changed
- EXP badges removed from what the game confirmed: vehicle delete / despawn previous, NPC scan, delete,
  flee, attack, hands up, outfits, freeze traffic & peds, riot, model changer.
- In-game self test: put an empty `selftest.run` in mods\\ViceVI; results go to ViceHook.log.

## 0.2.1-alpha (2026-12-02)

Fixed
- **Vehicle spawning loads the model first:** the model is now requested and loaded (up to 5 s) before spawnVehicle, as ViceHook's own
  spawn test does; the SDK call doesn't stream the model itself. Spawns 5 m ahead (never inside the player),
  retries once, and logs every step ("spawn ..." and ViceHook's "spawnVehicle: ..." lines in ViceHook.log).
- **A failed model check no longer blocks a spawn:** IS_MODEL_A_VEHICLE failing doesn't stop the attempt when the model is otherwise valid.
- **NPC clone and outfit swap load the ped model** before spawnPed.

Added
- Spawn by Model Name keeps exactly what you typed and accepts 64-bit keys (0x...).
- Vehicle Spawner > Add Current Vehicle to List: saves the exact key of the vehicle you're in to vehicles.txt.

## 0.2.0-alpha (2026-12-02)

First feature build, renamed from CustomMenu to **Vice VI** (`ViceVI.asi`, data in `mods\ViceVI\`).

Fixed
- **Input stopped working once the menu opened (0.1.0).** ViceHook's `blockGameInput` makes `GetAsyncKeyState`
  report nothing for every caller except ViceHook, plugins included. All input now comes through ViceHook's
  keyboard handler, which keeps working while the game's input is blocked.
- Text was drawn ~1.5 px low: centring now uses Segoe UI's real metrics (ViceHook's overlay font).
- Pad open/close moved to **RB + d-pad left** (ViceMenu already uses RB + d-pad right).

Added
- Vehicle spawner: all 327 vehicle models in 16 categories, spawn inside, despawn previous, search, spawn by
  model name. Keys are computed from model names (MurmurHash3, matches all 327 keys of the game's table).
- Vehicle options: instant repair, auto repair, indestructible, engine power x1-x50, top speed boost (EXP),
  max performance (EXP), boost / stop / flip, delete. RGB paint and part upgrades listed as N/A (no natives).
- Ped & Clothing: model changer over 2,319 ped names (each checked in game, rejected ones hidden), story
  characters (spawn / become), outfit-variant switching. Component sliders listed as N/A (no natives).
- NPC Inspector: scan, next / previous / aimed selection, on-screen 3D marker, freeze, clone, delete, bring,
  weapon sets, flee, attack, hands up, cower, jump, wander, stand still, scenarios, outfit swap.
- World: freeze traffic & peds, riot mode, clear area, densities, peds flee, no police, gravity.
- Time & Weather: slow-motion presets + fine speed, time-of-day scrubber, 11 weathers, keep weather, rain.
- Creator & Freecam: Ghost Observer (F9), detached freecam (script camera checked in game, no-clip
  fallback), flight speed, FOV, move player to camera.
- Bookmarks: named X/Y/Z spots in `bookmarks.txt`, rename, overwrite, delete, waypoint, go to coordinates.
- Mission: force mission fail (two presses).
- **Clean recording mode and more:** clean recording mode (F8), experimental-feature lock, persistent settings, diagnostics page, version in
  the header, background job fiber (menu keeps drawing while a spawn waits).
- `tools/extract_models.py`: rebuild the model lists with exact categories from your own .rpf files.
- `tests/sim`: runs the plugin source against a simulated game (72 checks).

## 0.1.0 (2026-12-02)

CustomMenu: UI framework only (themed menu, submenus, scrolling, four control types, placeholder sections).
