# `favouritelist.asp`: no 7.55 exe builder (#944)

Static-first read of the pinned 7.55 oracle. This note records a **negative
result**, not a port. A request shape cannot be ported from an exe read that
does not exist, and no URL, host, method, field or parameter is guessed here.

## Version pin and method

| Item | Value |
| --- | --- |
| Oracle | `OTwo.exe`, 5,029,888 B, SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b` |
| Tooling | REA 6.10.1, Ghidra 12.2 |
| Address rule | VA − `0x400000` = file offset, where REA reports a mapping |
| Scope | initialized `.text`, `.rdata`, `.data`, `.rsrc` and headers: 5,251,072 bytes searched |

## What the sweeps found

1. The page name is absent. A case-insensitive literal string search for
   `favouritelist` returned no match (`ev_b81900f850973f07fc7e5dd5c16eaca5fa855f19d2325bd233cdf8f2485d6146`).
   Byte sweeps of all initialized memory returned no occurrence of the ASCII
   sequences `favouritelist`, `favoritelist`, `favorit` or `Favorit`
   (`ev_62beb026cc4d5b5863196beedef18ccf5c9a160c28b07fe0b99033bc75183e0a`,
   `ev_bfa4949463d519d4980842dd9fcb143d3582c269e00ee552e65389628044c563`,
   `ev_acf5670af1e07ba18c2c2cd3f0d4dd9866de2500627fd95cf5a1ffaf420e12ae`,
   `ev_cba3b15ee02aa6aad97401a97f8417f0324e8bbbc7aa6b9ddc172701c33cc38e`).
   A procedure-name search for `fav` also returned no match
   (`ev_37f29247c5eb5518961522701ee175c73820913a5d2a60da545d2fbec230fe30`).
2. The `.asp` page-name inventory has nine defined strings and nine `.asp`
   byte occurrences, none named `favouritelist.asp`: `bingo/index.asp`,
   `gamefine_main.asp`, `FileUpload.aspx`, `gamemusic.asp`, `gift_input.aspx`,
   `payment_input.aspx`, `jamcard.asp`, `billing/imsi/buttons.asp` and the bare
   suffix `gameUser_list.asp` (VA `0x64df20`, file `0x24df20`)
   (`ev_33ee8d14b8f86bf1996c1b1bfdf2b09e60526bca39bd9331a3588819b63e66b8`,
   `ev_7a3de81d75d4b56846032db006b07f9750388db4244e1976f84af965f672d716`,
   `ev_7cfd1b3b94e248184e2c5629a90b8a4b4ccebc824ed4de2d44e71e9e4d32b0f2`).
3. All nine recorded static callers of the IE host creator `FUN_0057dac0`
   were decompiled in one batch: VAs `0x45e010`, `0x45ea60`, `0x45f190`,
   `0x495710`, `0x4c1b90`, `0x4d2ff0`, `0x4f3b30`, `0x4f4bd0`, `0x4f5730`.
   None builds a `favouritelist.asp` target
   (`ev_951dc73b0f7bd82e3a4a520be4615a60e53f1f0cf78ed27421e6a5eae6983c64`,
   batch view `ev_bb1668516d6a3edf885c60a8fd84579b298238db2875f8da3ca0302a8c976d75`).
   These are the nine sites inventoried in `docs/web-surfaces.md`; computed or
   indirect navigations are not discovery-complete there, so this sweep does
   not prove that no page-side link to such a page exists.

## Nearest exe arm (different page; do not alias)

The list-shaped browser navigation the exe does build is the Room friend/user
list. `FUN_00495710` (VA `0x495710`, file `0x95710`) resolves control
`0x13500047`, expands its rect by seven pixels on each horizontal edge,
appends the literal at VA `0x648398` (file `0x248398`)
`http://game1.o2jam.com/gamefind_new/gamefine_main.asp?USER_INDEX_ID=`, then
appends a runtime-written string at VA `0x7689c3`, then one of the two suffixes
at VA `0x64837c` / `0x648388` (files `0x24837c` / `0x248388`), `&GiftOn=F`
when the gift-record span `(0x76fc90 - 0x76fc8c) / 0x24` is zero and
`&GiftOn=T` otherwise. It passes the assembled string to `FUN_0057dac0`.
Evidence: `ev_506dd7ad84903af5ef843a27782ae03fc780016388a33259a602728de362d34d`.

The middle string is a writable global, not a pinned literal: its bytes are
zero in the admitted image and REA reports no authoritative file offset for
VA `0x7689c3`; 21 code sites reference it
(`ev_c6ffa349bb1d9bc8a1d5388cd515953dbaa1c7c36f5f8b869de65e43e5178c0f`,
`ev_eb7d1b50e84a6660a7e06ca41dccced959ccc068c7da0f1d77467d4c6eee0b74`).
Its content and field source stay OPEN, as recorded in `docs/web-surfaces.md`.
This page is `gamefine_main.asp`, not `favouritelist.asp`; the two must not be
treated as one surface.

## Verdict and next evidence step

**OPEN — no request shape to port.** No exe arm, caller, parameter set or
navigation for `favouritelist.asp` was found, so this lane ports nothing and
adds no guard. An absence guard would assert our own inventory, not an exe
behavior.

Next evidence step: capture the browser navigation in a Wine run with
`game1.o2jam.com` and `o2jam.nopp.co.kr` redirected to a local log page
(the hosts-redirect rung in `docs/web-surfaces.md`, #405), and inspect the
loaded page's links and scripts for a `favouritelist.asp` navigation. If the
page link exists, record its full URL, method, field names and the native sink
it targets; only then port that shape with a non-test caller. If no such
navigation is observed, mark the surface absent in 7.55 and stop porting it.

## Related evidence

- `docs/web-surfaces.md` — host-creation inventory and report-back seam.
- `docs/web-request-shape.md` — music-shop POST body and `gameUser_list.asp`
  suffix boundary.
- `docs/web-url-archive-audit.md` — archive state of the 16 direct URLs.
