# Dialog_SelectMusic control inventory and chrome wiring (#285)

Version pin: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Control names/codes below come from the installed `Interface1.opi`
`ControlList_Interface.txt` block `DAILOG_SELECTMUSIC` (archive typo
kept), paired by code ordinal with `Dialog_SelectMusic.bnd` rectangles
(`docs/file-formats/opi.md`). Behavior pins are static byte walks of
the read-only exe; file offset = VA − `0x400000`. No original bytes
are stored here. #272 staged the sheet with three body families held
back; #285 makes them paint-gated families instead of absent art.

## Pinned behavior families

- **Mode switch** — `MUISCSELECT 0x2720001A` and `RANDOMSELECT
  0x2720001B`. The dialog setup district (VA `0x44f8a0`, file
  `0x4f8a0`) sets the two buttons' state words and frame indices; the
  random-panel arm starting at VA `0x44f9a7` steps off `0x1A` onto
  `0x1B`, and the song-panel restore starting at VA `0x44fdc0` steps
  back. Both walk the five `RANDOM1_*` codes `0x2720104F..0x27201053`
  and the level codes `0x2720101C..0x27201020`, writing each control's
  state through `0x409bf0` (VA `0x44faca`/`0x44fac5` and neighbours).
  Only one panel is live.
- **Help sheets** — `LABELQUESTION 0x27200053` and `SEARCHQUESTION
  0x27200055` (VA `0x441a06`/`0x441a0f`, evidence
  `ev_2b66555bd8248ee3d24c6d5c385ab778c08af0af795a95b9b3c187b1349a1a47`).
  Each shows its own guide body (`0x27500054` / `0x27500056`) through
  helper VA `0x44f800` and hides the shared `LISTGUIDIMG 0x27500057`.
  The common hide-all arm is VA `0x441aa0`. The help ? buttons share
  rects with static art (#272 placement half): `Dialog_SelectMusic.ojs`
  bakes the dark plates at `(198,93)` and `(755,50)`; the rects still
  take clicks. Since #764 the authored `?` bodies stage as figures and
  paint only while their own sheet is active, so the plates stay
  visible at open. Both frames of each shipped `?` body are
  byte-identical, so no distinct hover face is claimed; that capture
  step stays OPEN.
- **CANCEL** — `0x27200003` (VA `0x43ea8c`, evidence
  `ev_62ffe70bf819443c4c9202d6b4ceaef33926d2128a4cb0b723b151bb322d7d66`).
  The arm plays SFX 2, emits relay event 100, calls the UI-close helper
  with `(-1, 1)`, then passes `0` to the shared sheet-close helper.
  OK's arm passes `1` after committing the staged row. Since #764 the
  shell's CANCEL closes the sheet and discards any queued 4000; OK
  still keeps it.
- **Button frames** — sprite-55 records of one button body are states,
  not stacked layers. The exe swaps a frame per control state; the
  dialog paints frame 0 for inactive bodies and the last frame for the
  chosen filter in each column (the opening `STEP1_ALL`/`STEP2_ALL`/
  `STEP3_ALL` faces in `reference-musicselect-4x3.png`).
- **Pager** — `UP/DOWN 0x27200044/0x27200045` and `LEFT/RIGHT
  0x27200046/0x27200047` land in the four-arm jump table at VA
  `0x43e9a0` (dispatch VA `0x43e2a8`: `code - 0x27200044`, `cmp 3`).
  UP/DOWN call the reorder helper VA `0x450740` and need a selected
  row; with none they raise caption VA `0x64586c` ("select a title to
  reorder first") on the shared notice `0x77acc8`. LEFT/RIGHT guard
  the page index (`dialog+0x6b4`) against the page count
  (`dialog+0x6b8`), so they clamp at the ends. On the result tab UP/
  DOWN are disabled (VA `0x43e52d`/`0x43e550`). Keyboard keys 11/12
  forward to LEFT/RIGHT (table VA `0x4419bc`).
- **Result/playlist tabs** — `0x2760002F`/`0x27600030` are handled in
  `FUN_0043e1f0` (VA `0x43e1f0`, file `0x43e1f0`, evidence
  `ev_43aeb5c6877e6ecee0652442d5da1ad0ea1adb44655479a2f7702a27f1890500`).
  Both clear the page (`+0x6b4`) and selected row (`+0x6b0`), then
  rebuild their own list; the result tab keeps the search rows and
  disables UP/DOWN, the playlist tab enables them and clears the
  status caption `0x27400042`. #763 stages this tab word and the
  page reset; the picked-list vector has no source in this client, so
  the playlist tab stages no rows and UP/DOWN stay inert.
- **Search** — `SEARCH_TITLE 0x27201049` sets the dialog search field
  to 0 (VA `0x43e92f`), `SEARCH_ARTIST 0x2720104A` to 1 (VA
  `0x43e957`); `SERACH 0x2720004C` runs the search (key-forward arm
  VA `0x44195e`). The filter compares the typed text against song
  title/artist using the key-name table at VA `0x6454d8` (file
  `0x2454d8`; indexed loads file `0x448c2`/`0x44ecc`, `strnicmp`
  call VA `0x5f3f0c`), decoded in `docs/xtd-table.md`.
- **Chosung grid** — `SERACH_INDEX0..41 0x27200058..0x27200081`
  (42 buttons) and the two special buttons `0x2720B082`/`0x2720B083`
  are filter inputs. `FUN_00444630` (VA `0x444630`, file `0x44630`,
  evidence `ev_e2707958704b39082183d3a41ad02ce2f9c3a4c5ebb40a0caf84443f77b1620b`)
  takes `code - 0x27200058` as a key index and keeps the keyed rows
  (stride `0x238`) whose title or artist starts with that key. The
  key-name strings read from VAs `0x64541c..0x6454d0` are 19 jamo
  (ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎㄲㄸㅃㅆㅉ), then 전체/최고/고급/중급/초급,
  then A..R; keys 0/2/5/6/8 also accept their doubled jamo (VA
  `0x645498` and neighbours). #762 wires all 42 buttons into the
  `select_rows` keyed filter: a press keeps only rows whose selected
  search column (title by default) starts with the key and restarts
  the pager.

### Contradiction: the two special-button immediates (#1207)

This note previously said the two special buttons stay OPEN because
"a full-image byte search found no code immediate for their control
codes". That claim is wrong and is kept here as a recorded
contradiction, not silently replaced. The EXE dispatch at file
`0x3e9b0` (VA `0x43e9b0`) has a direct case for each code: assembly
`0x441560` pushes the literal `0x2720b082` before calling
`FUN_004515a0`, and `0x4415ea` subtracts the literal `0x2720b083`
before calling `FUN_00451c80` (REA evidence
`ev_45e9eb5505cfaab6a86799a1b2bca128c6747d3323e514b743a1f0eacb5d6378`;
full export `ev_4600c066d5dd6829b56da811b814b5977a2abe5db64bcaa99e9bd2a1b08963da`).
The earlier byte search missed both sites, so its "no immediate"
premise fails. Against that, `docs/pins/control-screening.md` records
both rows as UNPORTED with live arms at `0x4515a0`/`0x451c80`
(evidence `ev_f10e43ea44e2f1cc0538cf10bb9fc0de7cb5c3504bf35f03e0d9a72b0e11292f`).
The arms do not "open the new/special row set" as that screening row
summarizes: they copy rows into the playlist after switching to the
result tab. Both sources are cited; the EXE arm is the behavior
oracle. The per-control verdicts and guards now live in
`docs/parity/coverage/music-select.md`.
- **Rows and filters** — `EXTEND1..10` are the ten visible row hit
  bands (ticket #15). `STEP1_*` bands, `STEP2_*` buckets and `STEP3_*`
  genres are the three wired filter columns (ticket #273). OK is
  ticket #232. The level cell now inks the row's per-chart catalog
  level (`entry+0x212` from record words `+24` low/high and `+28`, file
  `0x44268`; #761), with a dash for a zeroed word. The note and grade
  icon frames are still staged art only; no personal score table is
  available to stage a grade (#761 stays OPEN on that half). Other
  playlist-family controls (sort, check-all, remove-all, tabs,
  download/hear/info/rank) are display-only on the result tab this
  client stages; their playlist-tab behavior stays OPEN with the exe
  jump table above as the next evidence step.

## Full inventory (134 controls, block order)

| Control id | Code | Pinned behavior / state |
|---|---|---|
| `IDC_DIALOG_SELECTMUSIC` | `0x27000000` | sheet root — display-only |
| `IDC_BACK_DSMUSIC_1` | `0x27100001` | backdrop — display-only |
| `IDC_BUTTON_DSMUSIC_OK` | `0x27200002` | OK confirms staged pick and closes (#232) |
| `IDC_BUTTON_DSMUSIC_CANCEL` | `0x27200003` | CANCEL closes dialog without the OK commit (wired #764) |
| `IDC_BUTTON_DSMUSIC_EXTEND1` | `0x27017004` | result row hit band — interactive (#15) |
| `IDC_BUTTON_DSMUSIC_EXTEND2` | `0x27017005` | result row hit band — interactive (#15) |
| `IDC_BUTTON_DSMUSIC_EXTEND3` | `0x27017006` | result row hit band — interactive (#15) |
| `IDC_BUTTON_DSMUSIC_EXTEND4` | `0x27017007` | result row hit band — interactive (#15) |
| `IDC_BUTTON_DSMUSIC_EXTEND5` | `0x27017008` | result row hit band — interactive (#15) |
| `IDC_BUTTON_DSMUSIC_EXTEND6` | `0x27017009` | result row hit band — interactive (#15) |
| `IDC_BUTTON_DSMUSIC_EXTEND7` | `0x2701700A` | result row hit band — interactive (#15) |
| `IDC_BUTTON_DSMUSIC_EXTEND8` | `0x2701700B` | result row hit band — interactive (#15) |
| `IDC_BUTTON_DSMUSIC_EXTEND9` | `0x2701700C` | result row hit band — interactive (#15) |
| `IDC_BUTTON_DSMUSIC_EXTEND10` | `0x2701700D` | result row hit band — interactive (#15) |
| `IDC_IMAGE_DSMUSIC_CHECK` | `0x2750000E` | icon/static body — display-only |
| `IDC_IMAGE_DSMUSIC_REMOVE` | `0x2750000F` | icon/static body — display-only |
| `IDC_IMAGE_DSMUSIC_COLOR` | `0x27500010` | icon/static body — display-only |
| `IDC_IMAGE_DSMUSIC_IMG_DIFF` | `0x27500011` | icon/static body — display-only |
| `IDC_TEXT_DSMUSIC_TITLE` | `0x27400012` | caption — display-only (live text layer) |
| `IDC_TEXT_DSMUSIC_ARTIST` | `0x27400013` | caption — display-only (live text layer) |
| `IDC_TEXT_DSMUSIC_TXT_DIFF` | `0x27400014` | caption — display-only (live text layer) |
| `IDC_IMAGE_DSMUSIC_ISDOWN` | `0x27500015` | icon/static body — display-only |
| `IDC_IMAGE_DSMUSIC_HEAR` | `0x27500016` | icon/static body — display-only |
| `IDC_IMAGE_DSMUSIC_INFO` | `0x27500017` | icon/static body — display-only |
| `IDC_IMAGE_DSMUSIC_RANK` | `0x27500018` | icon/static body — display-only |
| `IDC_IMAGE_DSMUSIC_SELECT_BG` | `0x27500019` | icon/static body — display-only |
| `IDC_BUTTON_DSMUSIC_MUISCSELECT` | `0x2720001A` | mode switch — wired (#285) |
| `IDC_BUTTON_DSMUSIC_RANDOMSELECT` | `0x2720001B` | mode switch — wired (#285) |
| `IDC_BUTTON_DSMUSIC_STEP1_ALL` | `0x2720101C` | level filter / song-panel band — wired (#273, mode gate #285) |
| `IDC_BUTTON_DSMUSIC_STEP1_EASY` | `0x2720101D` | level filter / song-panel band — wired (#273, mode gate #285) |
| `IDC_BUTTON_DSMUSIC_STEP1_INTERMEDIATE` | `0x2720101E` | level filter / song-panel band — wired (#273, mode gate #285) |
| `IDC_BUTTON_DSMUSIC_STEP1_HIGH` | `0x2720101F` | level filter / song-panel band — wired (#273, mode gate #285) |
| `IDC_BUTTON_DSMUSIC_STEP1_HIGHEST` | `0x27201020` | level filter / song-panel band — wired (#273, mode gate #285) |
| `IDC_BUTTON_DSMUSIC_STEP2_ALL` | `0x2720B021` | label filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP2_GOLD` | `0x2720B022` | label filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP2_BLACK` | `0x2720B023` | label filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP2_BLUE` | `0x2720B024` | label filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP2_RED` | `0x2720B025` | label filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP2_SILVER` | `0x2720B026` | label filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP3_ALL` | `0x2720B027` | genre filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP3_BALLAD` | `0x2720B028` | genre filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP3_ROCK` | `0x2720B029` | genre filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP3_DANCE` | `0x2720B02A` | genre filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP3_HIPHOP_SOUL` | `0x2720B02B` | genre filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP3_JAZZ_FUNK` | `0x2720B02C` | genre filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP3_CLASSIC` | `0x2720B02D` | genre filter — wired (#273) |
| `IDC_BUTTON_DSMUSIC_STEP3_ETC` | `0x2720B02E` | genre filter — wired (#273) |
| `IDC_IMAGE_DSMUSIC_TABRESULT` | `0x2760002F` | tab art — interactive tab family, playlist OPEN |
| `IDC_IMAGE_DSMUSIC_TABPLAYLIST` | `0x27600030` | tab art — interactive tab family, playlist OPEN |
| `IDC_IMAGE_DSMUSIC_TABPLAYLIST_BACK` | `0x27500031` | tab art — interactive tab family, playlist OPEN |
| `IDC_IMAGE_DSMUSIC_TABPLAYLIST_ANI` | `0x27500032` | tab art — interactive tab family, playlist OPEN |
| `IDC_TEXT_DSMUSIC_TABRESULT` | `0x27400033` | caption — display-only (live text layer) |
| `IDC_TEXT_DSMUSIC_TABPLAYLIST` | `0x27400034` | caption — display-only (live text layer) |
| `IDC_BUTTON_DSMUSIC_SERACH_SORT_NEW` | `0x27200035` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_BUTTON_DSMUSIC_POPULAR` | `0x27200036` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_IMAGE_DSMUSIC_CHECKALL_BG` | `0x27500037` | icon/static body — display-only |
| `IDC_BUTTON_DSMUSIC_CHECKALL` | `0x27201038` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_IMAGE_DSMUSIC_REMOVALL_BG` | `0x27500039` | icon/static body — display-only |
| `IDC_BUTTON_DSMUSIC_REMOVEALL` | `0x2720003A` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_BUTTON_DSMUSIC_COLOR` | `0x2720003B` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_BUTTON_DSMUSIC_DIFF` | `0x2720003C` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_BUTTON_DSMUSIC_TITLE` | `0x2720003D` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_BUTTON_DSMUSIC_ARTIST` | `0x2720003E` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_BUTTON_DSMUSIC_DIFF_LEVEL` | `0x2720003F` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_BUTTON_DSMUSIC_ISDOWN` | `0x27200040` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_BUTTON_DSMUSIC_RANK` | `0x27200041` | playlist sort/selection control — display-only on result tab, OPEN |
| `IDC_TEXT_DSMUSIC_SERACHRESHLT` | `0x27400042` | caption — display-only (live text layer) |
| `IDC_IMAGE_DSMUSIC_UPDOWN_BG` | `0x27500043` | icon/static body — display-only |
| `IDC_BUTTON_DSMUSIC_UP` | `0x27200044` | playlist reorder — disabled on result tab; wired as inert (#285) |
| `IDC_BUTTON_DSMUSIC_DOWN` | `0x27200045` | playlist reorder — disabled on result tab; wired as inert (#285) |
| `IDC_BUTTON_DSMUSIC_LEFT` | `0x27200046` | result pager — wired (#285) |
| `IDC_BUTTON_DSMUSIC_RIGHT` | `0x27200047` | result pager — wired (#285) |
| `IDC_TEXT_DSMUSIC_PAGENUM` | `0x27400048` | pager caption — display-only, live page (#285) |
| `IDC_BUTTON_DSMUSIC_SEARCH_TITLE` | `0x27201049` | search field radio — wired (#285) |
| `IDC_BUTTON_DSMUSIC_SEARCH_ARTIST` | `0x2720104A` | search field radio — wired (#285) |
| `IDC_EDIT_DSMUSIC_SEARCH` | `0x2730004B` | search text input — wired (#285) |
| `IDC_BUTTON_DSMUSIC_SERACH` | `0x2720004C` | run search — wired (#285) |
| `IDC_IMAGE_DSMUSIC_RANDOM1_BG` | `0x2750004D` | random-panel body — paint-gated (#285) |
| `IDC_BUTTON_DSMUSIC_RANDOM1_ALL` | `0x2720004E` | random-panel body — paint-gated (#285) |
| `IDC_BUTTON_DSMUSIC_RANDOM1_EASY` | `0x2720104F` | random-panel body — paint-gated (#285) |
| `IDC_BUTTON_DSMUSIC_RANDOM1_INTERMEDIATE` | `0x27201050` | random-panel body — paint-gated (#285) |
| `IDC_BUTTON_DSMUSIC_RANDOM1_HIGH` | `0x27201051` | random-panel body — paint-gated (#285) |
| `IDC_BUTTON_DSMUSIC_RANDOM1_HIGHEST` | `0x27201052` | random-panel body — paint-gated (#285) |
| `IDC_BUTTON_DSMUSIC_LABELQUESTION` | `0x27200053` | help button — wired (#285) |
| `IDC_IMAGE_DSMUSIC_LABELGUIDIMG` | `0x27500054` | help sheet body — wired/paint-gated (#285) |
| `IDC_BUTTON_DSMUSIC_SEARCHQUESTION` | `0x27200055` | help button — wired (#285) |
| `IDC_IMAGE_DSMUSIC_SEARCHGUIDIMG` | `0x27500056` | help sheet body — wired/paint-gated (#285) |
| `IDC_IMAGE_DSMUSIC_LISTGUIDIMG` | `0x27500057` | help sheet body — wired/paint-gated (#285) |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX0` | `0x27200058` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX1` | `0x27200059` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX2` | `0x2720005A` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX3` | `0x2720005B` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX4` | `0x2720005C` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX5` | `0x2720005D` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX6` | `0x2720005E` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX7` | `0x2720005F` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX8` | `0x27200060` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX9` | `0x27200061` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX10` | `0x27200062` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX11` | `0x27200063` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX12` | `0x27200064` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX13` | `0x27200065` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX14` | `0x27200066` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX15` | `0x27200067` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX16` | `0x27200068` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX17` | `0x27200069` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX18` | `0x2720006A` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX19` | `0x2720006B` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX20` | `0x2720006C` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX21` | `0x2720006D` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX22` | `0x2720006E` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX23` | `0x2720006F` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX24` | `0x27200070` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX25` | `0x27200071` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX26` | `0x27200072` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX27` | `0x27200073` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX28` | `0x27200074` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX29` | `0x27200075` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX30` | `0x27200076` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX31` | `0x27200077` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX32` | `0x27200078` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX33` | `0x27200079` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX34` | `0x2720007A` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX35` | `0x2720007B` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX36` | `0x2720007C` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX37` | `0x2720007D` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX38` | `0x2720007E` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX39` | `0x2720007F` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX40` | `0x27200080` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_INDEX41` | `0x27200081` | chosung key-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_NEW` | `0x2720B082` | special-search button — interactive, OPEN family |
| `IDC_BUTTON_DSMUSIC_SERACH_SPECIAL1` | `0x2720B083` | special-search button — interactive, OPEN family |
| `IDC_TEXT_DSMUSIC_SERACH_NEW` | `0x27400084` | caption — display-only (live text layer) |
| `IDC_TEXT_DSMUSIC_SERACH_SPECIAL1` | `0x27400085` | caption — display-only (live text layer) |

## Guards

The behavior guards for the wired families live beside the shell's
song-dialog tests and name the live chain from boot staging to
`ScreenGame::click_select_music` / `paint_select_music_art`. The three
data-writer guards are `sort_rank_button_orders_staged_rows_by_rank`,
`sort_new_button_orders_rows_by_the_exe_date_bytes` and
`new_special_button_copies_group_one_rows_into_the_playlist`; each has
a red-proof in `docs/parity/coverage/music-select.md`: 

- `select_chrome_inventory_covers_every_bound_control` — the whole
  134-control inventory against the installed control list (skips
  cleanly when CI has no game data).
- `a_mode_switch_click_paints_the_random_panel_instead_of_the_level_buttons`
  — MUSELECT/RANDOMSELECT click through `click_select_chrome` into the
  paint-gated `.bnd` bodies.
- `a_help_button_click_shows_its_guide_sheet_and_hides_the_other` —
  LABELQUESTION/SEARCHQUESTION sheets, one at a time.
- `a_pager_press_moves_the_result_page_and_inks_the_new_caption` —
  LEFT/RIGHT clamp, pager caption ink.
- `a_search_submit_narrows_the_table_by_title_or_artist` — edit-box
  typing, field radios, SERACH submit, status banner.
- `a_chosung_index_click_keeps_only_songs_with_that_korean_initial` —
  an INDEX rect click through `click_select_chrome` into the keyed
  row rebuild and pager caption (#762).
- `a_playlist_tab_click_switches_the_row_source_and_resets_the_pager` —
  a tab image click through the same dispatcher into `select_rows`,
  the pager caption and the status line (#763).

All four wired-family guards were red-proved by disabling the
`click_select_chrome` call in `ScreenGame::click_select_music`. The
#272 placement guards are
`song_dialog_question_buttons_leave_the_baked_backdrop_plate_visible`
(red: 237 differing pixels in the label `?` rect) and
`song_dialog_inactive_button_bodies_paint_one_state_frame` (red: 4115
differing pixels in the OK body). Both red arms were reproduced by
running the tests before the fix; both now pass.

## #404 placement parity (2026-11-20)

`song_dialog_controls_keep_their_ordinal_paired_rects` extends the
inventory guard: each of the 134 authored `DAILOG_SELECTMUSIC` controls
must stage at the rect an independent ControlList + `.bnd` ordinal parse
names, while `SET` members land at parent origin plus their template
rect. Red-proof: swapping the OK and CANCEL rects in
`bind_entries_by_ordinal` fails the guard; restoring the file passes.
CI skips cleanly when `install-root` has no `Interface1.opi`.

Overlaps that the shipped art authors are not defects: BG plates under
their buttons, the random panel over the level column, the guide sheets
over the sheet, and the two dark `?` plates baked into
`Dialog_SelectMusic.ojs`. The authored `?` bodies stay unpainted at
open so those plates remain visible;
`song_dialog_question_buttons_leave_the_baked_backdrop_plate_visible`
pins that half. #764 adds the help-active half:
`a_help_button_click_reveals_its_authored_question_face` (synthetic
figure, no game data) and the shell's help-sheet gate. The exe's
hover face and any distinct help-active frame remain OPEN: both
shipped frames have identical pixels. This note pins geometry, not a
qualified exe frame.

## Row data writers (static read, 2026-12-03)

Full export `ev_7080f79e6a9358be33188dc69138faccce3c501fb0ede413d7f7df02a19bf833`
(Ghidra 12.2, 11,103 functions; VA = file offset + `0x400000`). The
three values the interactive residual waits on are written in two
places; no decompiled code is reproduced here.

- **Rank and date row fields** — `FUN_004441f0` (file `0x441f0`).
  Its caller `FUN_00441ac0` (file `0x41ac0`) copies one `0x1b4`-byte
  catalog record by value and passes the chosen difficulty slot; the
  builder stamps a `0x238`-byte select row. It searches the global
  rank table at `0x779818`/`0x77981c`, six bytes per song (`u16` song
  id, then one rank byte per difficulty), and writes the matching
  byte as a `u16` into row `+0x21c`. It also copies six bytes from the
  catalog record `+0x164` (the year/month/day words stamped by the
  trailer helper `FUN_0047b370`, file `0x7b370`) into row
  `+0x230..+0x235`.
- **Rank order** — `FUN_0043cda0` (file `0x3cda0`) compares the `u16`
  at row `+0x21c`; `FUN_0044e4d0` (file `0x4e4d0`, case 6) uses it for
  `RANK 0x27200041`, with the per-column direction byte at
  `DAT_007683c8`. A second press reverses this column only.
- **Newest order** — `FUN_0043ce00` (file `0x3ce00`) maps a date byte
  of zero to `0x1ff`, keeping any nonzero byte as-is.
  `FUN_0043ce30` (file `0x3ce30`) compares row `+0x230`, then `+0x232`,
  then `+0x231`, then the row id, all descending; `FUN_00454d40`
  (file `0x454d40`) applies that comparator to the result vector on
  `SORT_NEW 0x27200035` (dispatch file `0x3e9b0`) with no direction
  toggle.
- **Picked record word** — `FUN_00479f90` (file `0x79f90`) reads the
  `OJNList.dat` middle table 1 (16 bytes per entry: id, zero, group,
  zero) and stores its group word into the catalog record `+0x148`,
  stride `0x1b4`. Ghidra prints this dword as `record[0x52]` on an
  `int *`, the `+0x52` in the backlog. `FUN_004515a0` (file `0x4515a0`)
  matches a result row's id against that table and copies the row
  only when the word is `1` — the `NEW 0x2720b082` arm is a group-1
  copy, not the row check flag at `+0x228`. `FUN_0047d8b0` (file
  `0x7d8b0`) files group 1 into the new-song list when the group is
  below `2`.

## OPEN after this leg

The 42-button chosung INDEX grid (#762) and the result/playlist tab
state (#763) are wired. The UP/DOWN reorder stays OPEN: this client
still stages no result-tab playlist rows for it. The trailer date
reader is dead on the shipped `OJNList.dat` (`docs/ojnlist-trailer.md`),
so no live date bytes reach a row; the newest comparator is pinned at
a staged-data seam and its live source stays OPEN.
