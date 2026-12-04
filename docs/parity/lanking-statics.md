# Lanking region-source statics (#879, task 2)

## Scope and verdict

Static-first read of the 7.55 ranking board: name the source of each
player-visible region, pin it against the staged `State_Lanking.bnd` rect
list, and decide whether a painter cell-level ink divergence can be
proved. This lane does **not** re-pair a frame, close #879, or change
painter code.

Target: `OTwo.exe` 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA MCP / Ghidra 12.2, batch decompile and `search_bytes`; file offsets
are VA minus `0x400000`. No decompiled text or copyrighted bytes are
reproduced here.

**Verdict: static negative.** The exe has an authored ranking sheet
and a 2028 row-fill handler, but no Lanking paint path was found:
no control code, no UI event consumer, no rank-vector reader that
writes cell ink, and no installed state class. The row data source is
pinned; the region-to-ink mapping is our client's design, not an exe
behavior that can settle an ink divergence. The display-only, no-state
class reading is also recorded in `docs/exe-state-inventory.md` and
`docs/exe-function-coverage.md`. No cell-level painter fix is justified
by this evidence, so none was made.

## 1. The one pinned exe behavior: 2028 fills a rank-row vector

`FUN_0055b230` (VA `0x55b230`, file `0x15b230`; fresh batch
`ev_759b16e0f287e7adb6e801332f86283471b2da4d73aeb5791ea527cf39717b45`,
instruction read
`ev_901108e5e08fd2d32fde0881bd9458caac8dc70f29ef86be871e184ac7c5129b`;
older dossier `ev_7f09b7fa…` cited in `docs/overnight-evidence/u4-ranking-packs.md`)
does the following, in our words:

1. Clears a `0x124`-byte stack row (zero-fill call at file `0x15b2aa`)
   and reads a 4-byte rank word (file `0x15b2c0`). A rank below `1`
   pushes the zeroed row into the global vector at `0x77968c`
   (push call at file `0x15b2e1`).
2. A nonzero rank reads a string (call at file `0x15b2ed`), then three
   4-byte words (files `0x15b302`, `0x15b313`, `0x15b324`), one 1-byte
   word (file `0x15b335`) and one more 4-byte word (file `0x15b346`),
   and pushes the filled row (file `0x15b35e`).
3. Reads a 4-byte entry count (file `0x15b368`). A zero count pushes
   ten zeroed rows in a bounded 0..9 loop (files `0x15b37c`–`0x15b3bd`);
   a positive count pushes that many rows in the same read shape
   (files `0x15b3c2`–`0x15b49e`). The count is compared signed, so a
   negative count pushes nothing.
4. Posts UI event `(0x12, 0x7ec, 0, 0)` to the ControlList queue
   (argument pushes at files `0x15b4a3`–`0x15b4ac`).

Row storage uses a `0x124`-byte stride (division constant at file
`0x15b280`; vector span at files `0x15b25f`–`0x15b287`). The row copy
helper moves 73 dwords per row (`0x49 × 4 = 0x124`, `FUN_00569db0`
VA `0x569db0` / file `0x169db0`, and `FUN_005680f0` VA `0x5680f0` /
file `0x1680f0`; batch `ev_acf371ac40c7318b287c860f4c6d4c31aba16cb8815375abe9279e7895b28df7`
and `ev_47b47d87c947e0ce02471d7127f23e1cac7ce25ad838f275a82171dfb02d13da`).
The packet reader and string helper are `FUN_00555d20` (VA `0x555d20`,
file `0x155d20`) and `FUN_00555ea0` (VA `0x555ea0`, file `0x155ea0`);
batch `ev_0a9c93925a3b7369d6200b649c8ef8dc078e05adc0d0a6560af6da8ded8f4e33`.

What this function does **not** do: it writes no control, no text, no
sprite, no state id and no paint call. It only fills the vector and
posts an event. Field names (rank/nickname/battles/wins/win-rate/delta)
remain corroborated by Memoryer's response shape in
`docs/overnight-evidence/u4-ranking-packs.md`, not by a native cell
painter.

## 2. No Lanking paint path was found

Four independent static checks bound this result.

- **Only Lanking literal in the exe is a patch-section label.**
  `//StateLanking` at VA `0x64bd5c` (file `0x24bd5c`) has one xref,
  file `0x104d9d` inside `FUN_00504a40` (VA `0x504a40`, file
  `0x104a40`). That function reads a patch text file with four section
  names (`//Lightboard`, `//Stateroom`, `//StateWaiting`,
  `//StateLanking`) and passes their lines to generic text/patch helpers.
  It is a load-time patch parser, not a screen painter. Decompile batch
  `ev_759b16e0f287e7adb6e801332f86283471b2da4d73aeb5791ea527cf39717b45`;
  string search `ev_3b7a87b0eb71d2dc134ba8ec47fa094c2732d69c7ff5c03d07b0ca5c7f1bbf51`;
  xref `ev_6b202884907979d73ceb300d87c94ad2d302b7cdbcd5e853b91ede03516350d5`.
  No `State_Lanking.bnd` literal occurs in the exe (string search
  `ev_5a32ff73dffdde9102362848d3006f87864a9d2d5a58e1d6cf78100751ff6ecd`).

- **Every Lanking control code has zero literal references.** Exact
  little-endian dword sweeps over all 5,251,072 initialized bytes found
  no match for the top-row codes, all six left TEXT templates, all five
  left hit areas, the shared LANK row button, all eleven right hit
  areas, all six right TEXT templates, the picked-song caption, both
  pager pairs, the representative tier button `0x52200009`, page-number
  art, money texts, REFRESH and the notice board. Representative evidence ids:
  sorts `0x5220000f`
  `ev_944480c49def0be33a4e13d829a87878bcdd26169940dde5379eed9f5d763b16`,
  pager `0x52200015` `ev_01c8cee6c1eb67615dd14ce63b7f92f3e60856719e3147d8cb13bf56a0798968`,
  left hit `0x52041023` `ev_e4414d93c0eed72cbd82be193332d10c5b211114b8d8cc10368b91e095c6d188`,
  right hit `0x52042035` `ev_6cd0b572ede1fc78cef865823b47b77400732d3d348e781b9a7f72bfec08ea40`,
  rank cell `0x52400040` `ev_f87ffb56abb439a63d1ba2de2725c3716ba698efa7c8acc7820ddd6d195759a7`,
  caption `0x52400034` `ev_9e84bb98e7e277d716421cc001f9e9508c3bdbdadf8e2f0053fa5ab3748bc52e`.
  The complete sweep id list is in the appendix. This confirms the
  earlier image-wide dword sweep recorded in
  `/home/arnim/scratch/re-lanking-findings.md`.

- **The 2028 UI event has no second literal use.** A whole-image dword
  sweep for `0x7ec` found two byte matches: the real argument push at
  VA `0x55b4a8` (file `0x15b4a8`) inside the handler, and a false
  positive inside the instruction at VA `0x571589` (file `0x171589`),
  whose bytes overlap a `MOV` destination displacement and an
  immediate `7` in `FUN_00571520` (VA `0x571520`, file `0x171520`).
  Instruction check
  `ev_5b7675462fdda26e84cbffce64686410858d27bb1e4108223847787246c44842`;
  sweep `ev_f1c428b9e92ac43fbc78d614d498de35dd423ee90f75dbc235bfab53e0b3237e`.
  The shared ControlList message pump `FUN_00476330` (VA `0x476330`,
  file `0x76330`, batch
  `ev_01257ad68b40367b7a0e49dc8ae13f7f4ca8c91746ebb8a29d316166591e8da8`)
  switches on message types `1`..`0x1b` (dialog mounts) and `100`;
  it has no `0x7ec` arm and issues no Lanking text or ink call.

- **The rank vector has no painter reader.** The vector object at
  `0x77968c` has incoming references only from the 2028 handler's six
  append sites and one site in `FUN_0055f630` (VA `0x55f630`, file
  `0x15f630`, batch
  `ev_4da893a65e11371c136cf3cc609490bf0e1ef603e23c6a974301e33b8369d811`).
  That second function reads only the vector count to clear the vector
  before the Waiting START gate, then checks unrelated mode bytes;
  it never reads a row field and never writes text. Xrefs: vector
  `ev_67071b40c946faa8d4d9a852730b20d1a03bf19c46b7315e0f9799ba5bd38640`,
  begin pointer `ev_b157b6e8718c6dc483061dd5f5b180791e5ba4efc035664664f107db91835e6c`,
  end pointer `ev_c021085a7f978e5ee53d14416f5f3a73d7d6edc1336600ef1444cb9a50f63b03`.

This is a bounded negative: the exe ships no PDB and indirect vtable
calls are unresolved, so this cannot prove absence for a hypothetical
data-driven vtable consumer. The entry-path verdict in
`docs/parity/lanking.md` (`NA-STATICS`, evidence ids `ev_a18e4237…`,
`ev_5650f76b…`, `ev_ac6983f7…`, `ev_26ac6479…`) independently leaves
no known runtime route to such a consumer. Next evidence step remains
a stopped-state call trace / state-manager watch (`+0x50/+0x54`) on a
server-attended account, as named there.

## 3. Region ownership against the staged rect list

The staged source is `State_Lanking.bnd` (73 non-self rects) paired by
code ordinal with the authored `STATE_LANKING` block in
`ControlList_Interface.txt` (`docs/lanking.md` ownership rule). Rect
read-back used `o2jam-dump rect -a Interface1.opi <IDC_NAME>` against
`install-root/O2Jam/Image/Interface1.opi` SHA-256
`d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`.
These are staged data reads, not exe code evidence.

| Region | Authored source and staged rects (x,y,w,h) | Exe read found | Client owner / verdict |
|---|---|---|---|
| Backdrop and box lines | `IDC_BACK_LANKING` `0x52100001` `(0,0,800,600)`; box lines `0x52500003..06` around `(4,46)-(385,596)`; notice board `0x52500049` `(0,36,800,31)` and notice text `0x52500048` `(92,44,617,17)` | none; no code reference to these codes | `paint_lanking_scene` via `SceneArt`; art-only. No exe ink divergence claim. |
| Left row bands | `IDC_BUTTON_LVIEW_EX_1..5` `0x52041023..27`, 5 rects `(18,104+84·i,353,86)` for `i=0..4` (bottom row `(18,440,353,86)`) | none; all five code sweeps empty | `lanking_lview_slots` / `lanking_tiled_rect` in `screens/side.rs` and `paint_lanking_songs` in `screens/paint.rs`. Staged geometry is ours to tile; no exe painter pins the row origin. |
| Left cell texts | `IDC_TEXT_LVIEW_TITLE/ARTIST/EDITOR/GENRE/BPM/DIFF` `0x5240002B..30`, rects `(89,4,258,11)`, `(122,23,106,11)`, `(265,23,82,11)`, `(122,38,106,11)`, `(288,38,59,11)`, `(135,55,212,11)` inside the first row template | none; no code reference to any of the six codes | `LANKING_LVIEW_TEXT_CODES` + `paint_lanking_songs` maps catalog fields in that order. Cell order is authored, not exe-pinned. |
| Left row LANK art | `IDC_IMAGE_LVIEW_LANK` `0x52200031` `(290,67,56,17)` | none (code sweep empty) | `lanking_lank_slot` tiles this staged template over staged slots for hit-testing; painter does not ink it. |
| Sorts | `IDC_BUTTON_LANKING_TITLE/DIFF/BPM/ARTIST` `0x5220000F..12`, rects `(17,84,91,21)`, `(108,84,87,21)`, `(195,84,87,21)`, `(282,84,89,21)` | none; code sweeps for `0x0F` and all sibling sorts empty | `LankingSort::from_code` / `lanking_action_at`. Directions and page reset are marked ASSUMED in `docs/lanking.md`; no exe sort arm was found. |
| Left pager and page digits | buttons `0x52200015` `(198,532,45,21)`, `0x52200016` `(317,532,46,21)`; `MShop_PageNumber` art `0x52500019..1C` from `(246,534,14,17)` | none; sweeps for `0x15`/`0x16` and `0x19` empty | `LankingAction::LViewPrev/Next` and `lanking_page_window`. Left/right pairing ASSUMED. |
| Right pager and page digits | buttons `0x52200017` `(519,385,45,21)`, `0x52200018` `(638,385,46,21)`; art `0x5250001D..20` from `(567,386,14,17)` | none; sweeps for `0x17`/`0x18` empty | `LankingAction::RViewPrev/Next`; pairing ASSUMED. |
| Right row bands | `IDC_BUTTON_RVIEW_EX_1..11` `0x52042035..3F`, first `(431,125,341,11)`, second `(431,191,341,11)`, then 18 px pitch through `(431,353,341,11)` | none; all eleven code sweeps empty | `lanking_rview_slots` sorts by staged y. Slot zero as the self line and ten board rows are corroborated by the 2028 self-plus-ten shape, not by an exe painter. |
| Rank cells | `IDC_TEXT_RVIEW_LANK/NICKNAME/BATTLE_CONT/WIN_COUNT/WIN_PERSENT/UPDOWM` `0x52400040..45`, template rects `(0,0,22,11)`, `(27,0,131,11)`, `(161,0,44,11)`, `(212,0,44,11)`, `(260,0,40,11)`, `(318,0,23,11)`; arrow art `0x52500046` `(308,3,7,4)` | Data source only: 2028 row fields read into the `0x124`-byte row at files `0x15b2c0`–`0x15b35e`; no native consumer moves a row field into one of these cells | `LANKING_RVIEW_TEXT_CODES` + `lanking_rank_cells` / `paint_lanking_rank_row`. Order and blank-on-zero-rank are our display rules, explicitly not exe-pinned. |
| Picked-song caption | `IDC_TEXT_LANKING_MUSICNAME` `0x52400034` `(486,88,280,11)` | none; code sweep empty | `paint_lanking_caption`, named by row pick in `docs/lanking.md`; no exe cell writer. |
| Tiers / BATTLE / TOP100 / search / REFRESH / money texts | `0x52200007..0E`, `0x52300013`, `0x52200014`, `0x52200033`, `0x52400021..22` | none; representative sweeps for `0x09`, `0x33`, `0x21` empty | staged art only. display-only OPEN in `docs/lanking.md`; no client behavior is claimed here. |

## 4. Divergence decision

The mislabelled v3 pack must not be used: as `docs/lanking.md` records,
its `exe.png` is the Item Shop and its Rust PNG is byte-identical to
`itemshop-entry/rust.png`. No Lanking SSIM or region diff follows from
it, and the owner has confirmed the correction on #879.

There is no qualified Lanking exe frame, and the static read above
finds no exe painter whose cell ink could be compared with ours. The
client's tiled text cells, blank fill rows and sort/pager semantics are
therefore **unpinned design**, not a divergence from 7.55. No painter
literal, rect or expected pixel was changed; no mutation was claimed
because no production behavior changed. #879 stays OPEN for the
rig re-capture half, exactly as the issue states.

## Appendix: complete zero-match dword sweep ids

All sweeps used REA `search_bytes` over the same pinned image, with
`limit: 100`, and returned zero matches. Each pattern is the exact
little-endian control-code dword.

| Code | Evidence id |
|---|---|
| `0x5220000F` | `ev_944480c49def0be33a4e13d829a87878bcdd26169940dde5379eed9f5d763b16` |
| `0x52200010` | `ev_fe7b4e8be39b1d466f7392a1bf572634f6f9c4349c8e488d4f078fa19e8f051e` |
| `0x52200011` | `ev_de94204f57ce9c0d8664c35894ade67a3bee1dd4a9525a01ad82a91f4a0e3e4e` |
| `0x52200012` | `ev_55a8039f4923ca1975e198c7b7b433b549830a8484be6ca16b74b8626eacee4a` |
| `0x52200015` | `ev_01c8cee6c1eb67615dd14ce63b7f92f3e60856719e3147d8cb13bf56a0798968` |
| `0x52200016` | `ev_95d9b0e0dfb7bd2d72fcfdde68ced69887986248ae51e0c1e2316d9f7edc0ee4` |
| `0x52200017` | `ev_1ce9da4cf586ea7c645251e58458893864295d5bbb6a027d610ddb4888116434` |
| `0x52200018` | `ev_cd32461aee273e5cae3b565fb5d0b7c34a2deccfc4f4564c95656f6916e44f98` |
| `0x52200031` | `ev_726454cca3f7c50866ae8487a412959bae76796b53468130efdc4b2c076dc043` |
| `0x52200033` | `ev_337c4fd1c0937832226f59623ea4dbe14678cdd527873e406ef4d37998a0c3bb` |
| `0x52041023` | `ev_e4414d93c0eed72cbd82be193332d10c5b211114b8d8cc10368b91e095c6d188` |
| `0x52041024` | `ev_b697db48509f1f3aec735ff07eacd07d7270f6bf600462c1e19dd2430aeff9b4` |
| `0x52041025` | `ev_2c7e58c244501d6cd225c4e9d7307a2134e8e15645bd2076bd6c0ccd135a1fe1` |
| `0x52041026` | `ev_74bcb45dad072b6fbd6fad025e212ae750328372bcecad6177777c6f3c3bb4b7` |
| `0x52041027` | `ev_02c6e9c896cc62ca128528ab61573c376a489048ea2b5a11eadc17dc5e8c8149` |
| `0x52200009` | `ev_566b5fdf1013b57c0db67dee44f511fc54be40aab5d7ce3102b59663a9cbcab5` |
| `0x5240002B` | `ev_aa193617d9d7f7a293a1f817b343814ebb72780cc161b12a5af5eeef9428750f` |
| `0x5240002C` | `ev_22ce0c0358bd8847a14a30b137cf1a05530e2039d29bb846e7c2db5e57aa0adf` |
| `0x5240002D` | `ev_0322466694cbbfe65268890208eea9b74c46ddf63ba5d063fd1731ac406009de` |
| `0x5240002E` | `ev_92417bb63e73ead228030f2efd605f617e779152e5990eba9f0c59e4554c1ad8` |
| `0x5240002F` | `ev_6ef97ccaa1b32e9ba6289a336aac2962d2a231f72acb899856bf03c7b0453cab` |
| `0x52400030` | `ev_6d7ff8d7fb3996ab1cf44e8cd7a2c76bcc1bdd76df893e29feb2faf8a06628c4` |
| `0x52042035` | `ev_6cd0b572ede1fc78cef865823b47b77400732d3d348e781b9a7f72bfec08ea40` |
| `0x52042036` | `ev_59d07ea1bf8969d11bea7da99a7f9eca3ce834c094d6ce941216b2f0da7f0017` |
| `0x52042037` | `ev_7bf6f408d0b6299d92a3f6c6619a7c4008fe0cdcc0dfea806fb3f30595d7f7e9` |
| `0x52042038` | `ev_c737dd22723cc88d7e8134f99a57cd7eab908ad3e4c20541fd466b1a3f041870` |
| `0x52042039` | `ev_e4d76be4486cd51b7e32502d872cd45f363ec5eccc0de31a5587958452b4b935` |
| `0x5204203A` | `ev_d6b8060c264e8e36dd045e405e3a4ee5fc2386e7158fcf508ea74e4c6868c9af` |
| `0x5204203B` | `ev_46c7434b1d3e0adde4dca2e47dd229d5c2add452601a988d3e843665fc53f85f` |
| `0x5204203C` | `ev_1ed16a7003202e65846290ddeba190e5be174b692a35393093c294d7c22af6ac` |
| `0x5204203D` | `ev_6e4c0ad9fe9937a318bf4af79db28211c269f010e5458036fac0de3937d60756` |
| `0x5204203E` | `ev_93efa233c4678099de655e704094087ff409569b7d4f87c9e81cea9c94818e51` |
| `0x5204203F` | `ev_c7d049b4c9c9bae00cabf9e46e16d871e59188201550db5505356f835397acaa` |
| `0x52400034` | `ev_9e84bb98e7e277d716421cc001f9e9508c3bdbdadf8e2f0053fa5ab3748bc52e` |
| `0x52400040` | `ev_f87ffb56abb439a63d1ba2de2725c3716ba698efa7c8acc7820ddd6d195759a7` |
| `0x52400041` | `ev_48c812a55b8384cc6de4643b73f7a3e2363be4c5da5e4bff7b7d97d0f335da17` |
| `0x52400042` | `ev_166858203226c6c8642a7fe4e0fbfcadca06fe8f2922b37d24fe14ab69f3ecfa` |
| `0x52400043` | `ev_6d4b316f736ca26dbbfbadbc61669568e2254e86abcf6f3667bbfc244e173dca` |
| `0x52400044` | `ev_e2504c1f9139317438f2532d53b896df28f68b7dfc762a7fbbd24f7e68fcf5cb` |
| `0x52400045` | `ev_a63e0595755f0b5ba8ce2355bbba5689e6fe8dea189005b81b4ad6372ce1c61f` |
| `0x52500019` | `ev_3445d9bb06d6ecf652258d436e945f844e36ec048ab3a939c03f29e86e1be363` |
| `0x52400021` | `ev_aef72d7af7930cf486a63ecf73737296663e3916a38cdbf164637b85371396a1` |
| `0x52500049` | `ev_d73fbea5553c5739a76042fed381f3b345e559f74a63cd5df4c0d481c38f1679` |

Every code in the table returned an empty `matches` array. Sweeps not
listed here (remaining tier buttons and the other page-digit art)
were not run individually; the negative claim is limited to the rows
above and to the earlier image-wide sweep recorded in
`/home/arnim/scratch/re-lanking-findings.md`.
