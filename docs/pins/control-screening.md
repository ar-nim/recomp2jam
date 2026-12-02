# Interactive control screening — 7.55

Target: `OTwo.exe` 7.55, SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`. Input: `docs/pins/control-census.md` (619 ids; 213 UNHANDLED and 199 UNKNOWN screened here). Method: `docs/parity-method.md`; static evidence from a full `decompile_all` export, `ev_f10e43ea44e2f1cc0538cf10bb9fc0de7cb5c3504bf35f03e0d9a72b0e11292f`. Ghidra VA = file offset + `0x400000`. Every row below was read in that export; constants are spelled in hex and decimal in the decompiler output.

The verdict set is closed: `DEAD` (no live arm; the block or control is not reachable as an input), `RANGE` (covered by code arithmetic, not a per-id branch), `ELSEWHERE` (dispatch found in a function outside the census 66), `UNPORTED` (a real exe arm with no shell equivalent), and `PORTED` (the shell has the behavior under another code path). Only `UNPORTED` enters the residual queue. `HANDLED` in the census stays a grep signal; it is not re-verified here.

## Needs one more read

(none) — the full export settles all 412 screened rows. A row that could not be read would be listed here with the exact function or capture to read next, and would not appear in the table.

## Screened rows

| id | name | scene | previous status | verdict | evidence |
|---|---|---|---|---|---|
| 0x18000000 | IDC_STATE_AVI | avi | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x12000000 | IDC_STATE_CHANNEL | channel | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x12011007 | IDC_BUTTON_SCHANNEL_EXBUTTON1 | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x12011008 | IDC_BUTTON_SCHANNEL_EXBUTTON2 | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x12011009 | IDC_BUTTON_SCHANNEL_EXBUTTON3 | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x1201100A | IDC_BUTTON_SCHANNEL_EXBUTTON4 | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x1201100B | IDC_BUTTON_SCHANNEL_EXBUTTON5 | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x1201100C | IDC_BUTTON_SCHANNEL_EXBUTTON6 | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x1201100D | IDC_BUTTON_SCHANNEL_EXBUTTON7 | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x1201100E | IDC_BUTTON_SCHANNEL_EXBUTTON8 | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x1201100F | IDC_BUTTON_SCHANNEL_EXBUTTON9 | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x12011010 | IDC_BUTTON_SCHANNEL_EXBUTTON10 | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x12200002 | IDC_BUTTON_SCHANNEL_BACK | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x12200003 | IDC_BUTTON_SCHANNEL_RANK | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x12200004 | IDC_BUTTON_SCHANNEL_CONTESTRANK | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x12200005 | IDC_BUTTON_SCHANNEL_LEFT | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x12200006 | IDC_BUTTON_SCHANNEL_RIGHT | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x1220001B | IDC_BUTTON_SCHANNEL_CHOBO | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x1220001C | IDC_BUTTON_SCHANNEL_JUNGSU | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x1220001D | IDC_BUTTON_SCHANNEL_GOSU | channel | UNKNOWN | DEAD | STATE_CHANNEL stages this control with a zero rect (the block has no bind, state-open file 0x148a060) and no dispatch arm reads the code, so no hit area exists: the control is created, not absent |
| 0x8C01A003 | IDC_BUTTON_CHANNEL_INFO_EXTEND1 | channel | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/game/channel.rs channel_row_hit; exe file 0x474570 range 0x8c01a002..0x07 |
| 0x8C01A004 | IDC_BUTTON_CHANNEL_INFO_EXTEND2 | channel | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/game/channel.rs channel_row_hit; exe file 0x474570 range 0x8c01a002..0x07 |
| 0x8C01A005 | IDC_BUTTON_CHANNEL_INFO_EXTEND3 | channel | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/game/channel.rs channel_row_hit; exe file 0x474570 range 0x8c01a002..0x07 |
| 0x8C01A006 | IDC_BUTTON_CHANNEL_INFO_EXTEND4 | channel | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/game/channel.rs channel_row_hit; exe file 0x474570 range 0x8c01a002..0x07 |
| 0x8C02100C | IDC_SCROLL_CHANNEL_INFO | channel | UNKNOWN | ELSEWHERE | file 0x4749a0/0x4749f0 arm: channel-info scroll notify steps the list |
| 0x8C200002 | IDC_BUTTON_CHANNEL_INFO_CLOSE | channel | UNKNOWN | ELSEWHERE | file 0x474800 arm: channel-info X closes the sheet |
| 0x8C20000D | IDC_BUTTON_CHANNEL_SCROLLUP | channel | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the viewport through the parent notify at file 0x4749a0 |
| 0x8C20000E | IDC_BUTTON_CHANNEL_SCROLLDOWN | channel | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the viewport through the parent notify at file 0x4749a0 |
| 0x8C20000F | IDC_BUTTON_CHANNEL_SCROLLBAR | channel | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the viewport through the parent notify at file 0x4749a0 |
| 0x8C200010 | IDC_BUTTON_CHANNEL_SCROLLRANGE | channel | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the viewport through the parent notify at file 0x4749a0 |
| 0x8C20001B | IDC_BUTTON_CHANNEL_INFO_EXIT | channel | UNKNOWN | ELSEWHERE | file 0x474800 arm: channel-info EXIT closes the sheet |
| 0x8C201011 | IDC_BUTTON_CHANNEL_INFO_HARD | channel | UNKNOWN | UNPORTED | file 0x474630/0x58c6c0 arm: selects the channel mode host and port, then restarts the channel list |
| 0x8C201012 | IDC_BUTTON_CHANNEL_INFO_NORMAL | channel | UNHANDLED | UNPORTED | file 0x474630/0x58c6c0 arm: selects the channel mode host and port, then restarts the channel list |
| 0x8C201013 | IDC_BUTTON_CHANNEL_INFO_EASY | channel | UNHANDLED | UNPORTED | file 0x474630/0x58c6c0 arm: selects the channel mode host and port, then restarts the channel list |
| 0x8C201014 | IDC_BUTTON_CHANNEL_INFO_FREE | channel | UNHANDLED | UNPORTED | file 0x474630/0x58c6c0 arm: selects the channel mode host and port, then restarts the channel list |
| 0x8C201015 | IDC_BUTTON_CHANNEL_INFO_DRUM | channel | UNHANDLED | UNPORTED | file 0x474630/0x58c6c0 arm: selects the channel mode host and port, then restarts the channel list |
| 0x84200003 | IDC_BUTTON_EVENT_CLOSE | event | UNKNOWN | ELSEWHERE | file 0x45ed30 arm: EVENT CLOSE closes the event sheet |
| 0x14000000 | IDC_STATE_SHOP | item-shop | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x1401B077 | IDC_BUTTON_SSHOP_CART_EX2 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_CART_TOGGLE_FIRST_CODE (0x1401B076); exe file 0x99760 |
| 0x1401B078 | IDC_BUTTON_SSHOP_CART_EX3 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_CART_TOGGLE_FIRST_CODE (0x1401B076); exe file 0x99760 |
| 0x1401B079 | IDC_BUTTON_SSHOP_CART_EX4 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_CART_TOGGLE_FIRST_CODE (0x1401B076); exe file 0x99760 |
| 0x1401B07A | IDC_BUTTON_SSHOP_CART_EX5 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_CART_TOGGLE_FIRST_CODE (0x1401B076); exe file 0x99760 |
| 0x14023048 | IDC_SCROLL_SSHOP_MYBAG | item-shop | UNKNOWN | DEAD | shop pager child: no per-id arm; EXE pages through the parent scroll code at file 0x99760 |
| 0x1420001A | IDC_BUTTON_SSHOP_ITEMBUY3 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMBUY_FIRST_CODE (0x14200018); exe file 0x99760 |
| 0x1420001B | IDC_BUTTON_SSHOP_ITEMBUY4 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMBUY_FIRST_CODE (0x14200018); exe file 0x99760 |
| 0x1420001C | IDC_BUTTON_SSHOP_ITEMBUY5 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMBUY_FIRST_CODE (0x14200018); exe file 0x99760 |
| 0x1420001D | IDC_BUTTON_SSHOP_ITEMBUY6 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMBUY_FIRST_CODE (0x14200018); exe file 0x99760 |
| 0x1420001E | IDC_BUTTON_SSHOP_ITEMBUY7 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMBUY_FIRST_CODE (0x14200018); exe file 0x99760 |
| 0x1420001F | IDC_BUTTON_SSHOP_ITEMBUY8 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMBUY_FIRST_CODE (0x14200018); exe file 0x99760 |
| 0x14200020 | IDC_BUTTON_SSHOP_ITEMGIFT1 | item-shop | UNKNOWN | DEAD | gift row: no click arm; EXE only looks up the control to set its frame (file 0x499760) |
| 0x14200021 | IDC_BUTTON_SSHOP_ITEMGIFT2 | item-shop | UNKNOWN | DEAD | gift row: no click arm; EXE only looks up the control to set its frame (file 0x499760) |
| 0x14200022 | IDC_BUTTON_SSHOP_ITEMGIFT3 | item-shop | UNKNOWN | DEAD | gift row: no click arm; EXE only looks up the control to set its frame (file 0x499760) |
| 0x14200023 | IDC_BUTTON_SSHOP_ITEMGIFT4 | item-shop | UNKNOWN | DEAD | gift row: no click arm; EXE only looks up the control to set its frame (file 0x499760) |
| 0x14200024 | IDC_BUTTON_SSHOP_ITEMGIFT5 | item-shop | UNKNOWN | DEAD | gift row: no click arm; EXE only looks up the control to set its frame (file 0x499760) |
| 0x14200025 | IDC_BUTTON_SSHOP_ITEMGIFT6 | item-shop | UNKNOWN | DEAD | gift row: no click arm; EXE only looks up the control to set its frame (file 0x499760) |
| 0x14200026 | IDC_BUTTON_SSHOP_ITEMGIFT7 | item-shop | UNKNOWN | DEAD | gift row: no click arm; EXE only looks up the control to set its frame (file 0x499760) |
| 0x14200027 | IDC_BUTTON_SSHOP_ITEMGIFT8 | item-shop | UNKNOWN | DEAD | gift row: no click arm; EXE only looks up the control to set its frame (file 0x499760) |
| 0x14200048 | IDC_BUTTON_SSHOP_SITEMLEFT | item-shop | UNKNOWN | PORTED | crates/o2jam-shell/src/screens/side.rs shop_action_for_code (SHOP_SCROLL_LEFT/RIGHT_CODE); exe file 0x99760 |
| 0x14200049 | IDC_BUTTON_SSHOP_SITEMRIGHT | item-shop | UNKNOWN | PORTED | crates/o2jam-shell/src/screens/side.rs shop_action_for_code (SHOP_SCROLL_LEFT/RIGHT_CODE); exe file 0x99760 |
| 0x1420004A | IDC_BUTTON_SSHOP_SITEMBAR | item-shop | UNKNOWN | DEAD | shop pager child: no per-id arm; EXE pages through the parent scroll code at file 0x99760 |
| 0x1420004B | IDC_BUTTON_SSHOP_SITEMRANGE | item-shop | UNKNOWN | DEAD | shop pager child: no per-id arm; EXE pages through the parent scroll code at file 0x99760 |
| 0x1420004E | IDC_BUTTON_SSHOP_SMYBAGRIGHT | item-shop | UNKNOWN | DEAD | shop bag pager child: no per-id arm; EXE pages through the parent bag code at file 0x99760 |
| 0x1420004F | IDC_BUTTON_SSHOP_SMYBAGBAR | item-shop | UNKNOWN | DEAD | shop pager child: no per-id arm; EXE pages through the parent scroll code at file 0x99760 |
| 0x14200050 | IDC_BUTTON_SSHOP_SMYBAGRANGE | item-shop | UNKNOWN | DEAD | shop pager child: no per-id arm; EXE pages through the parent scroll code at file 0x99760 |
| 0x14200065 | IDC_BUTTON_SSHOP_ITEMPRE2 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMPRE_FIRST_CODE (0x14200064); exe file 0x99760 |
| 0x14200066 | IDC_BUTTON_SSHOP_ITEMPRE3 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMPRE_FIRST_CODE (0x14200064); exe file 0x99760 |
| 0x14200067 | IDC_BUTTON_SSHOP_ITEMPRE4 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMPRE_FIRST_CODE (0x14200064); exe file 0x99760 |
| 0x14200068 | IDC_BUTTON_SSHOP_ITEMPRE5 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMPRE_FIRST_CODE (0x14200064); exe file 0x99760 |
| 0x14200069 | IDC_BUTTON_SSHOP_ITEMPRE6 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMPRE_FIRST_CODE (0x14200064); exe file 0x99760 |
| 0x1420006A | IDC_BUTTON_SSHOP_ITEMPRE7 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMPRE_FIRST_CODE (0x14200064); exe file 0x99760 |
| 0x1420006B | IDC_BUTTON_SSHOP_ITEMPRE8 | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_ITEMPRE_FIRST_CODE (0x14200064); exe file 0x99760 |
| 0x1420100B | IDC_BUTTON_SSHOP_FASHION | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_CATEGORY_FIRST_CODE (0x1420100A); exe file 0x98bc0 |
| 0x1420100C | IDC_BUTTON_SSHOP_ACCESSORY | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_CATEGORY_FIRST_CODE (0x1420100A); exe file 0x98bc0 |
| 0x1420100D | IDC_BUTTON_SSHOP_BEAUTY | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_CATEGORY_FIRST_CODE (0x1420100A); exe file 0x98bc0 |
| 0x1420100E | IDC_BUTTON_SSHOP_INSTRUMENT | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_CATEGORY_FIRST_CODE (0x1420100A); exe file 0x98bc0 |
| 0x1420109C | IDC_BUTTON_SSHOP_EXTMENU_NORMAL | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x1420109D | IDC_BUTTON_SSHOP_EXTMENU_AQUA | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x1420109E | IDC_BUTTON_SSHOP_EXTMENU_ELETEN | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x1420109F | IDC_BUTTON_SSHOP_EXTMENU_GRAFFITI | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x142010A0 | IDC_BUTTON_SSHOP_EXTMENU_BIKINI | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x142010A1 | IDC_BUTTON_SSHOP_EXTMENU_CRUSH | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x142010A2 | IDC_BUTTON_SSHOP_EXTMENU_WONDERLAND | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x142010A3 | IDC_BUTTON_SSHOP_EXTMENU_MEGANUT | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x142010A4 | IDC_BUTTON_SSHOP_EXTMENU_CRYSTAL | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x142010A5 | IDC_BUTTON_SSHOP_EXTMENU_DRACONIC | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x142010A6 | IDC_BUTTON_SSHOP_EXTMENU_EVENT | item-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_EXTMENU_FIRST_CODE (0x1420109B); exe file 0x98bc0 |
| 0x14208012 | IDC_BUTTON_SSHOP_SUBMENU1 | item-shop | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_SUBMENU_FIRST_CODE (0x14208012); exe file 0x498bc0 range |
| 0x14208013 | IDC_BUTTON_SSHOP_SUBMENU2 | item-shop | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_SUBMENU_FIRST_CODE (0x14208012); exe file 0x498bc0 range |
| 0x14208014 | IDC_BUTTON_SSHOP_SUBMENU3 | item-shop | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_SUBMENU_FIRST_CODE (0x14208012); exe file 0x498bc0 range |
| 0x14208015 | IDC_BUTTON_SSHOP_SUBMENU4 | item-shop | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_SUBMENU_FIRST_CODE (0x14208012); exe file 0x498bc0 range |
| 0x14208016 | IDC_BUTTON_SSHOP_SUBMENU5 | item-shop | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_SUBMENU_FIRST_CODE (0x14208012); exe file 0x498bc0 range |
| 0x14208017 | IDC_BUTTON_SSHOP_SUBMENU6 | item-shop | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SHOP_SUBMENU_FIRST_CODE (0x14208012); exe file 0x498bc0 range |
| 0x82200002 | IDC_BUTTON_SHOPPINGBAG_ADD_GEM | item-shop | UNKNOWN | ELSEWHERE | file 0x45da70 arm: shopping-bag GEM button opens the gem charge page |
| 0x82200003 | IDC_BUTTON_SHOPPINGBAG_ADD_CASH | item-shop | UNKNOWN | ELSEWHERE | file 0x45da70 arm: shopping-bag CASH button opens the cash charge page |
| 0x82200004 | IDC_BUTTON_SHOPPINGBAG_ADD_CANCEL | item-shop | UNKNOWN | ELSEWHERE | file 0x45da70 arm: shopping-bag CANCEL closes the add sheet |
| 0x52000000 | IDC_STATE_LANKING | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52041023 | IDC_BUTTON_LVIEW_EX_1 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52041024 | IDC_BUTTON_LVIEW_EX_2 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52041025 | IDC_BUTTON_LVIEW_EX_3 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52041026 | IDC_BUTTON_LVIEW_EX_4 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52041027 | IDC_BUTTON_LVIEW_EX_5 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52042035 | IDC_BUTTON_RVIEW_EX_1 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52042036 | IDC_BUTTON_RVIEW_EX_2 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52042037 | IDC_BUTTON_RVIEW_EX_3 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52042038 | IDC_BUTTON_RVIEW_EX_4 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52042039 | IDC_BUTTON_RVIEW_EX_5 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5204203A | IDC_BUTTON_RVIEW_EX_6 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5204203B | IDC_BUTTON_RVIEW_EX_7 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5204203C | IDC_BUTTON_RVIEW_EX_8 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5204203D | IDC_BUTTON_RVIEW_EX_9 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5204203E | IDC_BUTTON_RVIEW_EX_10 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5204203F | IDC_BUTTON_RVIEW_EX_11 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200002 | IDC_BUTTON_LANKING_EXIT | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200007 | IDC_BUTTON_LANKING_BATTLE | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200008 | IDC_BUTTON_LANKING_TOP100 | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200009 | IDC_BUTTON_LANKING_ALL | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5220000A | IDC_BUTTON_LANKING_GOLD | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5220000B | IDC_BUTTON_LANKING_BLACK | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5220000C | IDC_BUTTON_LANKING_BLUE | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5220000D | IDC_BUTTON_LANKING_RED | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5220000E | IDC_BUTTON_LANKING_SILVER | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x5220000F | IDC_BUTTON_LANKING_TITLE | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200010 | IDC_BUTTON_LANKING_DIFF | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200011 | IDC_BUTTON_LANKING_BPM | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200012 | IDC_BUTTON_LANKING_ARTIST | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200014 | IDC_BUTTON_LANKING_SEARCH | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200015 | IDC_BUTTON_LANKING_LPAGE_LEFT | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200016 | IDC_BUTTON_LANKING_LPAGE_RIGHT | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200017 | IDC_BUTTON_LANKING_RPAGE_LEFT | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200018 | IDC_BUTTON_LANKING_RPAGE_RIGHT | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52200033 | IDC_BUTTON_LANKING_REFRESH | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x52300013 | IDC_EDIT_LANKING_SEARCH | lanking | UNKNOWN | DEAD | display-only lanking block: generic open at file 0x148a060; no id arm or literal in ev_f10e43ea… |
| 0x29200004 | IDC_BUTTON_WHISPER_OK | messenger | UNHANDLED | UNPORTED | file 0x57970 arm: validates the typed nickname and sends or cancels a whisper |
| 0x29200005 | IDC_BUTTON_WHISPER_CANCEL | messenger | UNHANDLED | UNPORTED | file 0x57970 arm: validates the typed nickname and sends or cancels a whisper |
| 0x29300003 | IDC_EDIT_WHISPER | messenger | UNKNOWN | DEAD | messenger edit/list: no arm; EXE only creates/looks it up at file 0x45fb60 |
| 0x2B200002 | IDC_BUTTON_EMOTION_CLOSE | messenger | UNHANDLED | UNPORTED | file 0x459e60 arm: closes the emotion sheet or turns its page |
| 0x2B200003 | IDC_BUTTON_EMOTION_LEFT | messenger | UNHANDLED | UNPORTED | file 0x459e60 arm: closes the emotion sheet or turns its page |
| 0x2B200004 | IDC_BUTTON_EMOTION_RIGHT | messenger | UNHANDLED | UNPORTED | file 0x459e60 arm: closes the emotion sheet or turns its page |
| 0x2E200004 | IDC_BUTTON_SEARCHNICKNAME | messenger | UNHANDLED | UNPORTED | file 0x5bd50 arm: validates a nickname and forwards it to the change request |
| 0x86021041 | IDC_SCROLL_MESSENGER_MAIN_FRIEND | messenger | UNKNOWN | ELSEWHERE | file 0x462840 arm: friend-list scroll notify steps the friend viewport |
| 0x86022046 | IDC_SCROLL_MESSENGER_MAIN_CHAT | messenger | UNKNOWN | ELSEWHERE | file 0x4628d0 arm: chat-list scroll notify steps the chat viewport |
| 0x86041003 | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND1 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x86041004 | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND2 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x86041005 | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND3 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x86041006 | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND4 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x86041007 | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND5 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x86041008 | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND6 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x86041009 | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND7 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x8604100A | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND8 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x8604100B | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND9 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x8604100C | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND10 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x8604100D | IDC_BUTTON2_MESSENGER_FRIEND_EXTEND11 | messenger | UNHANDLED | UNPORTED | file 0x460730/0x460f50/0x462670 arm: picks a friend row and highlights its face |
| 0x86042012 | IDC_BUTTON2_MESSENGER_NOTE_EXTEND1 | messenger | UNHANDLED | UNPORTED | file 0x461500 arm: picks a note row and refreshes its text panel |
| 0x86042013 | IDC_BUTTON2_MESSENGER_NOTE_EXTEND2 | messenger | UNHANDLED | UNPORTED | file 0x461500 arm: picks a note row and refreshes its text panel |
| 0x86042014 | IDC_BUTTON2_MESSENGER_NOTE_EXTEND3 | messenger | UNHANDLED | UNPORTED | file 0x461500 arm: picks a note row and refreshes its text panel |
| 0x86042015 | IDC_BUTTON2_MESSENGER_NOTE_EXTEND4 | messenger | UNHANDLED | UNPORTED | file 0x461500 arm: picks a note row and refreshes its text panel |
| 0x86042016 | IDC_BUTTON2_MESSENGER_NOTE_EXTEND5 | messenger | UNHANDLED | UNPORTED | file 0x461500 arm: picks a note row and refreshes its text panel |
| 0x86042017 | IDC_BUTTON2_MESSENGER_NOTE_EXTEND6 | messenger | UNHANDLED | UNPORTED | file 0x461500 arm: picks a note row and refreshes its text panel |
| 0x86042018 | IDC_BUTTON2_MESSENGER_NOTE_EXTEND7 | messenger | UNHANDLED | UNPORTED | file 0x461500 arm: picks a note row and refreshes its text panel |
| 0x86042019 | IDC_BUTTON2_MESSENGER_NOTE_EXTEND8 | messenger | UNHANDLED | UNPORTED | file 0x461500 arm: picks a note row and refreshes its text panel |
| 0x86200002 | IDC_BUTTON_MESSENGER_MAIN_CLOSE | messenger | UNHANDLED | UNPORTED | file 0x461500 arm: closes the messenger main sheet and stores its last tab |
| 0x86200021 | IDC_BUTTON_MESSENGER_MAIN_NOTEPAGELEFT | messenger | UNHANDLED | UNPORTED | file 0x461500 -> 0x463a00 arm: turns the note page and reloads its rows |
| 0x86200022 | IDC_BUTTON_MESSENGER_MAIN_NOTEPAGERIGHT | messenger | UNHANDLED | UNPORTED | file 0x461500 -> 0x463a00 arm: turns the note page and reloads its rows |
| 0x86200024 | IDC_BUTTON_MESSENGER_MAIN_NOTESEND | messenger | UNHANDLED | UNPORTED | file 0x461500 -> 0x478c90 arm: validates the note draft and posts one note |
| 0x86200034 | IDC_BUTTON_MESSENGER_MAIN_CHAT_TAPUP | messenger | UNHANDLED | UNPORTED | file 0x461500 -> 0x4337c0 arm: steps the chat-tab strip up or down |
| 0x86200035 | IDC_BUTTON_MESSENGER_MAIN_CHAT_TAPDOWN | messenger | UNHANDLED | UNPORTED | file 0x461500 -> 0x4337c0 arm: steps the chat-tab strip up or down |
| 0x86200038 | IDC_BUTTON_MESSENGER_MAIN_FRIEND_ADD | messenger | UNHANDLED | UNPORTED | file 0x461500 -> 0x478c90 arm: opens the friend-add sheet |
| 0x86200039 | IDC_BUTTON_MESSENGER_MAIN_GROUP_ADD | messenger | UNKNOWN | DEAD | messenger edit/list: no arm; EXE only creates/looks it up at file 0x45fb60 |
| 0x86200042 | IDC_BUTTON_MESSENGER_MAIN_SCROLLUP | messenger | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the messenger panes through parent notify at file 0x462840 |
| 0x86200043 | IDC_BUTTON_MESSENGER_MAIN_SCROLLDOWN | messenger | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the messenger panes through parent notify at file 0x462840 |
| 0x86200044 | IDC_BUTTON_MESSENGER_MAIN_SCROLLBAR | messenger | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the messenger panes through parent notify at file 0x462840 |
| 0x86200045 | IDC_BUTTON_MESSENGER_MAIN_SCROLLRANGE | messenger | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the messenger panes through parent notify at file 0x462840 |
| 0x86200047 | IDC_BUTTON_MESSENGER_MAIN_CHAT_SCROLLUP | messenger | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the messenger panes through parent notify at file 0x462840 |
| 0x86200048 | IDC_BUTTON_MESSENGER_MAIN_CHAT_SCROLLDOWN | messenger | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the messenger panes through parent notify at file 0x462840 |
| 0x86200049 | IDC_BUTTON_MESSENGER_MAIN_CHAT_SCROLLBAR | messenger | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the messenger panes through parent notify at file 0x462840 |
| 0x8620004A | IDC_BUTTON_MESSENGER_MAIN_CHAT_SCROLLRANGE | messenger | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps the messenger panes through parent notify at file 0x462840 |
| 0x8620004D | IDC_BUTTON_MESSENGER_MAIN_CHAT_CLOSE | messenger | UNHANDLED | UNPORTED | file 0x461500 -> 0x468650 arm: opens a chat tab for the selected friend |
| 0x86201025 | IDC_BUTTON_MESSENGER_MAIN_FRIENDLIST_TAP | messenger | UNHANDLED | UNPORTED | file 0x461500 -> 0x4688a0 arm: switches the main panel to the friend list |
| 0x86201026 | IDC_BUTTON_MESSENGER_MAIN_NOTE_TAP | messenger | UNHANDLED | UNPORTED | file 0x461500 -> 0x4688a0/0x471430 arm: switches or opens one of the main panel tabs |
| 0x8620B027 | IDC_BUTTON_MESSENGER_MAIN_CHAT1_TAP | messenger | UNKNOWN | UNPORTED | file 0x461500 -> 0x4684d0 arm: cycles the four chat-room tabs |
| 0x8620B028 | IDC_BUTTON_MESSENGER_MAIN_CHAT2_TAP | messenger | UNKNOWN | UNPORTED | file 0x461500 -> 0x4684d0 arm: cycles the four chat-room tabs |
| 0x8620B029 | IDC_BUTTON_MESSENGER_MAIN_CHAT3_TAP | messenger | UNKNOWN | UNPORTED | file 0x461500 -> 0x4684d0 arm: cycles the four chat-room tabs |
| 0x8620B02A | IDC_BUTTON_MESSENGER_MAIN_CHAT4_TAP | messenger | UNKNOWN | UNPORTED | file 0x461500 -> 0x4684d0 arm: cycles the four chat-room tabs |
| 0x8630003F | IDC_EDIT_MESSENGER_MAIN_CHAT | messenger | UNKNOWN | DEAD | messenger edit/list: no arm; EXE only creates/looks it up at file 0x45fb60 |
| 0x86800040 | IDC_LIST_MESSENGER_MAIN_CHAT | messenger | UNKNOWN | DEAD | messenger edit/list: no arm; EXE only creates/looks it up at file 0x45fb60 |
| 0x87200002 | IDC_BUTTON_MESSENGER_FRIENDADD_OK | messenger | UNKNOWN | ELSEWHERE | file 0x46e4f0 arm: friend-add OK submits the nickname search |
| 0x87200003 | IDC_BUTTON_MESSENGER_FRIENDADD_CANCEL | messenger | UNKNOWN | ELSEWHERE | file 0x46e4f0 arm: friend-add CANCEL closes the sheet |
| 0x87200005 | IDC_BUTTON_MESSENGER_FRIENDADD_SEARCH | messenger | UNKNOWN | ELSEWHERE | file 0x46e4f0 arm: friend-add SEARCH sends the nickname query |
| 0x87300004 | IDC_EDIT_MESSENGER_FRIENDADD_NICKNAME | messenger | UNKNOWN | DEAD | messenger edit/list: no arm; EXE only creates/looks it up at file 0x45fb60 |
| 0x88200002 | IDC_BUTTON_MESSENGER_QUESTION_OK | messenger | UNKNOWN | ELSEWHERE | file 0x46f680 arm: messenger question OK accepts |
| 0x88200003 | IDC_BUTTON_MESSENGER_QUESTION_CANCEL | messenger | UNKNOWN | ELSEWHERE | file 0x46f680 arm: messenger question CANCEL refuses |
| 0x89200002 | IDC_BUTTON_MESSENGER_NOTE_CLOSE | messenger | UNHANDLED | UNPORTED | file 0x471430 arm: closes the note sheet or posts/replies/saves a note |
| 0x89200003 | IDC_BUTTON_MESSENGER_NOTE_SEARCH | messenger | UNHANDLED | UNPORTED | file 0x471430 -> 0x478c90 arm: focuses the note search edit |
| 0x89200009 | IDC_BUTTON_MESSENGER_NOTE_REPLY | messenger | UNHANDLED | UNPORTED | file 0x471430 arm: closes the note sheet or posts/replies/saves a note |
| 0x8920000A | IDC_BUTTON_MESSENGER_NOTE_SAVE | messenger | UNHANDLED | UNPORTED | file 0x471430 arm: closes the note sheet or posts/replies/saves a note |
| 0x89300004 | IDC_EDIT_MESSENGER_NOTE_SERACH | messenger | UNKNOWN | DEAD | messenger edit/list: no arm; EXE only creates/looks it up at file 0x45fb60 |
| 0x89300005 | IDC_EDIT_MESSENGER_NOTE_MESSAGE | messenger | UNKNOWN | DEAD | messenger edit/list: no arm; EXE only creates/looks it up at file 0x45fb60 |
| 0x8B200002 | IDC_BUTTON_MESSENGER_INFORMATION_OK | messenger | UNKNOWN | ELSEWHERE | file 0x472940 arm: messenger information OK closes the sheet |
| 0x27017006 | IDC_BUTTON_DSMUSIC_EXTEND3 | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_row_hit with SELECT_ROW_TOP/PITCH; exe file 0x3e9b0 range 0x27017003..0x0e |
| 0x27017007 | IDC_BUTTON_DSMUSIC_EXTEND4 | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_row_hit with SELECT_ROW_TOP/PITCH; exe file 0x3e9b0 range 0x27017003..0x0e |
| 0x27017008 | IDC_BUTTON_DSMUSIC_EXTEND5 | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_row_hit with SELECT_ROW_TOP/PITCH; exe file 0x3e9b0 range 0x27017003..0x0e |
| 0x27017009 | IDC_BUTTON_DSMUSIC_EXTEND6 | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_row_hit with SELECT_ROW_TOP/PITCH; exe file 0x3e9b0 range 0x27017003..0x0e |
| 0x2701700A | IDC_BUTTON_DSMUSIC_EXTEND7 | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_row_hit with SELECT_ROW_TOP/PITCH; exe file 0x3e9b0 range 0x27017003..0x0e |
| 0x2701700B | IDC_BUTTON_DSMUSIC_EXTEND8 | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_row_hit with SELECT_ROW_TOP/PITCH; exe file 0x3e9b0 range 0x27017003..0x0e |
| 0x2701700C | IDC_BUTTON_DSMUSIC_EXTEND9 | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_row_hit with SELECT_ROW_TOP/PITCH; exe file 0x3e9b0 range 0x27017003..0x0e |
| 0x2701700D | IDC_BUTTON_DSMUSIC_EXTEND10 | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_row_hit with SELECT_ROW_TOP/PITCH; exe file 0x3e9b0 range 0x27017003..0x0e |
| 0x2720001A | IDC_BUTTON_DSMUSIC_MUISCSELECT | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_chrome_action_at (SELECT_MODE_BUTTONS); exe file 0x3e9b0 |
| 0x2720001B | IDC_BUTTON_DSMUSIC_RANDOMSELECT | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_chrome_action_at (SELECT_MODE_BUTTONS); exe file 0x3e9b0 |
| 0x27200035 | IDC_BUTTON_DSMUSIC_SERACH_SORT_NEW | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x454d40 arm: re-sorts the result rows by newest date |
| 0x27200036 | IDC_BUTTON_DSMUSIC_POPULAR | music-select | UNKNOWN | DEAD | no arm in the full export; only a state write at file 0x446630 |
| 0x2720003A | IDC_BUTTON_DSMUSIC_REMOVEALL | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x4337c0 arm: removes every picked row and rebuilds the playlist |
| 0x2720003B | IDC_BUTTON_DSMUSIC_COLOR | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x44e4d0 arm: sorts staged result/playlist rows by the chosen column |
| 0x2720003C | IDC_BUTTON_DSMUSIC_DIFF | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x44e4d0 arm: sorts staged result/playlist rows by the chosen column |
| 0x2720003D | IDC_BUTTON_DSMUSIC_TITLE | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x44e4d0 arm: sorts staged result/playlist rows by the chosen column |
| 0x2720003E | IDC_BUTTON_DSMUSIC_ARTIST | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x44e4d0 arm: sorts staged result/playlist rows by the chosen column |
| 0x2720003F | IDC_BUTTON_DSMUSIC_DIFF_LEVEL | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x44e4d0 arm: sorts staged result/playlist rows by the chosen column |
| 0x27200040 | IDC_BUTTON_DSMUSIC_ISDOWN | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x44e4d0 arm: sorts staged result/playlist rows by the chosen column |
| 0x27200041 | IDC_BUTTON_DSMUSIC_RANK | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x44e4d0 arm: sorts staged result/playlist rows by the chosen column |
| 0x27200044 | IDC_BUTTON_DSMUSIC_UP | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs SELECT_PAGER_BUTTONS -> click_select_chrome; exe file 0x3e1f0 |
| 0x27200045 | IDC_BUTTON_DSMUSIC_DOWN | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs SELECT_PAGER_BUTTONS -> click_select_chrome; exe file 0x3e1f0 |
| 0x27200046 | IDC_BUTTON_DSMUSIC_LEFT | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs SELECT_PAGER_BUTTONS -> click_select_chrome; exe file 0x3e1f0 |
| 0x27200047 | IDC_BUTTON_DSMUSIC_RIGHT | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs SELECT_PAGER_BUTTONS -> click_select_chrome; exe file 0x3e1f0 |
| 0x2720004C | IDC_BUTTON_DSMUSIC_SERACH | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/game/mod.rs click_select_chrome SelectChromeAction::Search; exe file 0x3e9b0 |
| 0x2720004E | IDC_BUTTON_DSMUSIC_RANDOM1_ALL | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x4337c0 arm: toggles one difficulty bit in the random-selection mask |
| 0x27200053 | IDC_BUTTON_DSMUSIC_LABELQUESTION | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_chrome_action_at (SELECT_HELP_BUTTONS); exe file 0x419f0 |
| 0x27200055 | IDC_BUTTON_DSMUSIC_SEARCHQUESTION | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs select_chrome_action_at (SELECT_HELP_BUTTONS); exe file 0x419f0 |
| 0x27200059 | IDC_BUTTON_DSMUSIC_SERACH_INDEX1 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720005A | IDC_BUTTON_DSMUSIC_SERACH_INDEX2 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720005B | IDC_BUTTON_DSMUSIC_SERACH_INDEX3 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720005C | IDC_BUTTON_DSMUSIC_SERACH_INDEX4 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720005D | IDC_BUTTON_DSMUSIC_SERACH_INDEX5 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720005E | IDC_BUTTON_DSMUSIC_SERACH_INDEX6 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720005F | IDC_BUTTON_DSMUSIC_SERACH_INDEX7 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200060 | IDC_BUTTON_DSMUSIC_SERACH_INDEX8 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200061 | IDC_BUTTON_DSMUSIC_SERACH_INDEX9 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200062 | IDC_BUTTON_DSMUSIC_SERACH_INDEX10 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200063 | IDC_BUTTON_DSMUSIC_SERACH_INDEX11 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200064 | IDC_BUTTON_DSMUSIC_SERACH_INDEX12 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200065 | IDC_BUTTON_DSMUSIC_SERACH_INDEX13 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200066 | IDC_BUTTON_DSMUSIC_SERACH_INDEX14 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200067 | IDC_BUTTON_DSMUSIC_SERACH_INDEX15 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200068 | IDC_BUTTON_DSMUSIC_SERACH_INDEX16 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200069 | IDC_BUTTON_DSMUSIC_SERACH_INDEX17 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720006A | IDC_BUTTON_DSMUSIC_SERACH_INDEX18 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720006B | IDC_BUTTON_DSMUSIC_SERACH_INDEX19 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720006C | IDC_BUTTON_DSMUSIC_SERACH_INDEX20 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720006D | IDC_BUTTON_DSMUSIC_SERACH_INDEX21 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720006E | IDC_BUTTON_DSMUSIC_SERACH_INDEX22 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720006F | IDC_BUTTON_DSMUSIC_SERACH_INDEX23 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200070 | IDC_BUTTON_DSMUSIC_SERACH_INDEX24 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200071 | IDC_BUTTON_DSMUSIC_SERACH_INDEX25 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200072 | IDC_BUTTON_DSMUSIC_SERACH_INDEX26 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200073 | IDC_BUTTON_DSMUSIC_SERACH_INDEX27 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200074 | IDC_BUTTON_DSMUSIC_SERACH_INDEX28 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200075 | IDC_BUTTON_DSMUSIC_SERACH_INDEX29 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200076 | IDC_BUTTON_DSMUSIC_SERACH_INDEX30 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200077 | IDC_BUTTON_DSMUSIC_SERACH_INDEX31 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200078 | IDC_BUTTON_DSMUSIC_SERACH_INDEX32 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200079 | IDC_BUTTON_DSMUSIC_SERACH_INDEX33 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720007A | IDC_BUTTON_DSMUSIC_SERACH_INDEX34 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720007B | IDC_BUTTON_DSMUSIC_SERACH_INDEX35 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720007C | IDC_BUTTON_DSMUSIC_SERACH_INDEX36 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720007D | IDC_BUTTON_DSMUSIC_SERACH_INDEX37 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720007E | IDC_BUTTON_DSMUSIC_SERACH_INDEX38 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720007F | IDC_BUTTON_DSMUSIC_SERACH_INDEX39 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200080 | IDC_BUTTON_DSMUSIC_SERACH_INDEX40 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x27200081 | IDC_BUTTON_DSMUSIC_SERACH_INDEX41 | music-select | UNHANDLED | RANGE | crates/o2jam-file/src/tables/mid.rs code - 0x27200058; exe file 0x4464c |
| 0x2720101C | IDC_BUTTON_DSMUSIC_STEP1_ALL | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LEVEL_BUTTONS; exe file 0x3e9b0, code - 0x2720101C |
| 0x2720101D | IDC_BUTTON_DSMUSIC_STEP1_EASY | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LEVEL_BUTTONS; exe file 0x3e9b0, code - 0x2720101C |
| 0x2720101E | IDC_BUTTON_DSMUSIC_STEP1_INTERMEDIATE | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LEVEL_BUTTONS; exe file 0x3e9b0, code - 0x2720101C |
| 0x2720101F | IDC_BUTTON_DSMUSIC_STEP1_HIGH | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LEVEL_BUTTONS; exe file 0x3e9b0, code - 0x2720101C |
| 0x27201020 | IDC_BUTTON_DSMUSIC_STEP1_HIGHEST | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LEVEL_BUTTONS; exe file 0x3e9b0, code - 0x2720101C |
| 0x27201038 | IDC_BUTTON_DSMUSIC_CHECKALL | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x44ac50 arm: marks every row picked and rebuilds the picked list |
| 0x27201049 | IDC_BUTTON_DSMUSIC_SEARCH_TITLE | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs SELECT_SEARCH_BUTTONS -> SelectChromeAction::SearchField; exe file 0x3e1f0 |
| 0x2720104A | IDC_BUTTON_DSMUSIC_SEARCH_ARTIST | music-select | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs SELECT_SEARCH_BUTTONS -> SelectChromeAction::SearchField; exe file 0x3e1f0 |
| 0x2720104F | IDC_BUTTON_DSMUSIC_RANDOM1_EASY | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x4337c0 arm: toggles one difficulty bit in the random-selection mask |
| 0x27201050 | IDC_BUTTON_DSMUSIC_RANDOM1_INTERMEDIATE | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x4337c0 arm: toggles one difficulty bit in the random-selection mask |
| 0x27201051 | IDC_BUTTON_DSMUSIC_RANDOM1_HIGH | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x4337c0 arm: toggles one difficulty bit in the random-selection mask |
| 0x27201052 | IDC_BUTTON_DSMUSIC_RANDOM1_HIGHEST | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x4337c0 arm: toggles one difficulty bit in the random-selection mask |
| 0x2720B021 | IDC_BUTTON_DSMUSIC_STEP2_ALL | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LABEL_BUTTONS; exe file 0x3e9b0, code - 0x2720B021 |
| 0x2720B022 | IDC_BUTTON_DSMUSIC_STEP2_GOLD | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LABEL_BUTTONS; exe file 0x3e9b0, code - 0x2720B021 |
| 0x2720B023 | IDC_BUTTON_DSMUSIC_STEP2_BLACK | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LABEL_BUTTONS; exe file 0x3e9b0, code - 0x2720B021 |
| 0x2720B024 | IDC_BUTTON_DSMUSIC_STEP2_BLUE | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LABEL_BUTTONS; exe file 0x3e9b0, code - 0x2720B021 |
| 0x2720B025 | IDC_BUTTON_DSMUSIC_STEP2_RED | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LABEL_BUTTONS; exe file 0x3e9b0, code - 0x2720B021 |
| 0x2720B026 | IDC_BUTTON_DSMUSIC_STEP2_SILVER | music-select | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_LABEL_BUTTONS; exe file 0x3e9b0, code - 0x2720B021 |
| 0x2720B027 | IDC_BUTTON_DSMUSIC_STEP3_ALL | music-select | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_GENRE_BUTTONS; exe file 0x3e9b0, code - 0x2720B027 |
| 0x2720B028 | IDC_BUTTON_DSMUSIC_STEP3_BALLAD | music-select | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_GENRE_BUTTONS; exe file 0x3e9b0, code - 0x2720B027 |
| 0x2720B029 | IDC_BUTTON_DSMUSIC_STEP3_ROCK | music-select | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_GENRE_BUTTONS; exe file 0x3e9b0, code - 0x2720B027 |
| 0x2720B02A | IDC_BUTTON_DSMUSIC_STEP3_DANCE | music-select | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_GENRE_BUTTONS; exe file 0x3e9b0, code - 0x2720B027 |
| 0x2720B02B | IDC_BUTTON_DSMUSIC_STEP3_HIPHOP_SOUL | music-select | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_GENRE_BUTTONS; exe file 0x3e9b0, code - 0x2720B027 |
| 0x2720B02C | IDC_BUTTON_DSMUSIC_STEP3_JAZZ_FUNK | music-select | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_GENRE_BUTTONS; exe file 0x3e9b0, code - 0x2720B027 |
| 0x2720B02D | IDC_BUTTON_DSMUSIC_STEP3_CLASSIC | music-select | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_GENRE_BUTTONS; exe file 0x3e9b0, code - 0x2720B027 |
| 0x2720B02E | IDC_BUTTON_DSMUSIC_STEP3_ETC | music-select | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs SELECT_GENRE_BUTTONS; exe file 0x3e9b0, code - 0x2720B027 |
| 0x2720B082 | IDC_BUTTON_DSMUSIC_SERACH_NEW | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x4515a0/0x451c80 arm: clears search state and opens the new/special row set |
| 0x2720B083 | IDC_BUTTON_DSMUSIC_SERACH_SPECIAL1 | music-select | UNHANDLED | UNPORTED | file 0x3e9b0 -> 0x4515a0/0x451c80 arm: clears search state and opens the new/special row set |
| 0x2730004B | IDC_EDIT_DSMUSIC_SEARCH | music-select | UNKNOWN | PORTED | crates/o2jam-shell/src/screens/side.rs SELECT_CHROME_FAMILY_NEEDLES search -> select_search_draft; exe file 0x43d4b0 stages the edit |
| 0x81200002 | IDC_BUTTON_MUSICINFO_CANCEL | music-select | UNKNOWN | ELSEWHERE | file 0x45d6b0 arm: MUSICINFO CANCEL closes the info sheet |
| 0x81200014 | IDC_BUTTON_MUSICINFO_QUESTION | music-select | UNKNOWN | DEAD | full export ev_f10e43ea… (11,103 functions, 0x401000+): no arm or literal |
| 0x1A000000 | IDC_STATE_MSHOP | music-shop | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x1A01802E | IDC_BUTTON_MS_EX_2 | music-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_EX_FIRST_CODE (0x1A01802D); exe file 0xc7f70 |
| 0x1A01802F | IDC_BUTTON_MS_EX_3 | music-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_EX_FIRST_CODE (0x1A01802D); exe file 0xc7f70 |
| 0x1A018030 | IDC_BUTTON_MS_EX_4 | music-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_EX_FIRST_CODE (0x1A01802D); exe file 0xc7f70 |
| 0x1A018031 | IDC_BUTTON_MS_EX_5 | music-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_EX_FIRST_CODE (0x1A01802D); exe file 0xc7f70 |
| 0x1A01B061 | IDC_BUTTON_MSHOP_CART_EX2 | music-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_CART_TOGGLE_FIRST_CODE (0x1A01B060); exe file 0xc7f70 |
| 0x1A01B062 | IDC_BUTTON_MSHOP_CART_EX3 | music-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_CART_TOGGLE_FIRST_CODE (0x1A01B060); exe file 0xc7f70 |
| 0x1A01B063 | IDC_BUTTON_MSHOP_CART_EX4 | music-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_CART_TOGGLE_FIRST_CODE (0x1A01B060); exe file 0xc7f70 |
| 0x1A01B064 | IDC_BUTTON_MSHOP_CART_EX5 | music-shop | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_CART_TOGGLE_FIRST_CODE (0x1A01B060); exe file 0xc7f70 |
| 0x1A20007D | IDC_BUTTON_MSHOP_TOP100 | music-shop | UNKNOWN | PORTED | crates/o2jam-shell/src/screens/game/musicshop.rs stage_music_shop_top100_entry_state (MSHOP_TOP100_CODE); exe file 0x4d5720 |
| 0x1A20007F | IDC_BUTTON_MSHOP_MS_7KEY | music-shop | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/side.rs MSHOP_RANK_7KEY_CODE -> music_shop_rank_header_key; exe file 0x4c7f70 |
| 0x1A201010 | IDC_BUTTON_MSHOP_MS_NEW | music-shop | UNKNOWN | DEAD | file 0x4c6d70 names entry state; no click arm in the full export |
| 0x1A201011 | IDC_BUTTON_MSHOP_MS_GOLD | music-shop | UNHANDLED | UNPORTED | file 0x4ca820 -> 0x513c60 arm: switches the music-shop rank table by tier |
| 0x1A201012 | IDC_BUTTON_MSHOP_MS_BLACK | music-shop | UNHANDLED | UNPORTED | file 0x4ca820 -> 0x513c60 arm: switches the music-shop rank table by tier |
| 0x1A201013 | IDC_BUTTON_MSHOP_MS_BLUE | music-shop | UNHANDLED | UNPORTED | file 0x4ca820 -> 0x513c60 arm: switches the music-shop rank table by tier |
| 0x1A201014 | IDC_BUTTON_MSHOP_MS_RED | music-shop | UNHANDLED | UNPORTED | file 0x4ca820 -> 0x513c60 arm: switches the music-shop rank table by tier |
| 0x1A201015 | IDC_BUTTON_MSHOP_MS_SILVER | music-shop | UNHANDLED | UNPORTED | file 0x4ca820 -> 0x513c60 arm: switches the music-shop rank table by tier |
| 0x1A30007B | IDC_EDIT_MSHOP_SEARCH | music-shop | UNKNOWN | PORTED | crates/o2jam-shell/src/screens/side.rs MSHOP_SEARCH_EDIT_CODE -> music shop search draft; exe file 0x4c72a0 |
| 0x1A502074 | IDC_BUTTON_MSHOP_SHOWALL | music-shop | UNKNOWN | DEAD | file 0x4c6d70 names entry state; no click arm in the full export |
| 0x1A502075 | IDC_BUTTON_MSHOP_SHOWNOTBUY | music-shop | UNKNOWN | DEAD | file 0x4c6d70 names entry state; no click arm in the full export |
| 0x15000000 | IDC_STATE_MYROOM | myroom | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x1501C04B | IDC_BUTTON_SMYROOM_GIFTBOX_EX2 | myroom | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_GIFT_FIRST_CODE (0x1501C04A); exe file 0xa3ee0 |
| 0x1501C04C | IDC_BUTTON_SMYROOM_GIFTBOX_EX3 | myroom | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_GIFT_FIRST_CODE (0x1501C04A); exe file 0xa3ee0 |
| 0x1501C04D | IDC_BUTTON_SMYROOM_GIFTBOX_EX4 | myroom | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_GIFT_FIRST_CODE (0x1501C04A); exe file 0xa3ee0 |
| 0x1501C04E | IDC_BUTTON_SMYROOM_GIFTBOX_EX5 | myroom | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_GIFT_FIRST_CODE (0x1501C04A); exe file 0xa3ee0 |
| 0x1502102C | IDC_SCROLL_SMYROOM_MYBAG | myroom | UNKNOWN | DEAD | myroom bag pager child: no per-id arm; EXE pages through the slot panel at file 0xa3ee0 |
| 0x15200005 | IDC_BUTTON_SMYROOM_INSTRUMENT | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x15200006 | IDC_BUTTON_SMYROOM_HAIR | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x15200007 | IDC_BUTTON_SMYROOM_ARTICLE | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x15200008 | IDC_BUTTON_SMYROOM_GLOVES | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x15200009 | IDC_BUTTON_SMYROOM_NECKLACE | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x1520000A | IDC_BUTTON_SMYROOM_JACKET | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x1520000B | IDC_BUTTON_SMYROOM_PANTS | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x1520000C | IDC_BUTTON_SMYROOM_GLASSES | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x1520000D | IDC_BUTTON_SMYROOM_EARRING | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x1520000E | IDC_BUTTON_SMYROOM_CLOTHINGART | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x1520000F | IDC_BUTTON_SMYROOM_SHOES | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side/myroom.rs MYROOM_SLOT_FIRST_CODE (0x15200005); exe file 0xa3ee0 |
| 0x1520002F | IDC_BUTTON_SMYROOM_SMYBAGBAR | myroom | UNKNOWN | DEAD | myroom bag pager child: no per-id arm; EXE pages through the slot panel at file 0xa3ee0 |
| 0x15200030 | IDC_BUTTON_SMYROOM_SMYBAGRANGE | myroom | UNKNOWN | DEAD | myroom bag pager child: no per-id arm; EXE pages through the slot panel at file 0xa3ee0 |
| 0x1A019047 | IDC_BUTTON_MY_EX1 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A019048 | IDC_BUTTON_MY_EX2 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A019049 | IDC_BUTTON_MY_EX3 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A01904A | IDC_BUTTON_MY_EX4 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A01904B | IDC_BUTTON_MY_EX5 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A01904C | IDC_BUTTON_MY_EX6 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A01904D | IDC_BUTTON_MY_EX7 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A01904E | IDC_BUTTON_MY_EX8 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A01904F | IDC_BUTTON_MY_EX9 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A019050 | IDC_BUTTON_MY_EX10 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A019051 | IDC_BUTTON_MY_EX11 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x1A019052 | IDC_BUTTON_MY_EX12 | myroom | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs MSHOP_OWNED_FIRST_CODE (0x1A019047); exe file 0x4c72a0 |
| 0x2C200002 | IDC_BUTTON_GIFT_OK | myroom | UNHANDLED | UNPORTED | file 0x45a430 arm: closes the gift sheet or pages its gift box |
| 0x2C200003 | IDC_BUTTON_GIFT_GOGIFTBOX | myroom | UNHANDLED | UNPORTED | file 0x45a430 arm: closes the gift sheet or pages its gift box |
| 0x2C200004 | IDC_BUTTON_GIFT_LEFT | myroom | UNHANDLED | UNPORTED | file 0x45a430 arm: closes the gift sheet or pages its gift box |
| 0x2C200005 | IDC_BUTTON_GIFT_RIGHT | myroom | UNHANDLED | UNPORTED | file 0x45a430 arm: closes the gift sheet or pages its gift box |
| 0x25209008 | IDC_BUTTON_DOPTION_3KEY_1 | options | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs OPTION_KEY_3KEY_FIRST (0x25209008); exe file 0x383d0 |
| 0x25209009 | IDC_BUTTON_DOPTION_3KEY_2 | options | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs OPTION_KEY_3KEY_FIRST (0x25209008); exe file 0x383d0 |
| 0x2520900A | IDC_BUTTON_DOPTION_3KEY_3 | options | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs OPTION_KEY_3KEY_FIRST (0x25209008); exe file 0x383d0 |
| 0x2520900B | IDC_BUTTON_DOPTION_3KEY_4 | options | UNKNOWN | RANGE | crates/o2jam-shell/src/screens/side.rs OPTION_KEY_3KEY_FIRST (0x25209008); exe file 0x383d0 |
| 0x2520900D | IDC_BUTTON_DOPTION_KEY2 | options | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs OPTION_KEY_LANE_FIRST (0x2520900C); exe file 0x383d0 |
| 0x2520900E | IDC_BUTTON_DOPTION_KEY3 | options | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs OPTION_KEY_LANE_FIRST (0x2520900C); exe file 0x383d0 |
| 0x2520900F | IDC_BUTTON_DOPTION_KEY4 | options | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs OPTION_KEY_LANE_FIRST (0x2520900C); exe file 0x383d0 |
| 0x25209010 | IDC_BUTTON_DOPTION_KEY5 | options | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs OPTION_KEY_LANE_FIRST (0x2520900C); exe file 0x383d0 |
| 0x25209011 | IDC_BUTTON_DOPTION_KEY6 | options | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs OPTION_KEY_LANE_FIRST (0x2520900C); exe file 0x383d0 |
| 0x25209012 | IDC_BUTTON_DOPTION_KEY7 | options | UNHANDLED | RANGE | crates/o2jam-shell/src/screens/side.rs OPTION_KEY_LANE_FIRST (0x2520900C); exe file 0x383d0 |
| 0x28300003 | IDC_EDIT_DPASSWORD | password | UNKNOWN | DEAD | password edit: no arm; EXE only creates/reads it at file 0x456af0 |
| 0x1D000000 | IDC_STATE_PAYMENT | payment | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x1D200004 | IDC_BUTTON_SPAYMENT_EXIT | payment | UNKNOWN | ELSEWHERE | file 0x4f3d60 arm: PAYMENT EXIT closes the billing sheet |
| 0x1E000000 | IDC_STATE_PAYMENT2 | payment | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x1E200004 | IDC_BUTTON_SPAYMENT2_EXIT | payment | UNHANDLED | UNPORTED | file 0x4f5150 arm: sends the payment2 close message to the web window |
| 0x1E20000C | IDC_BUTTON_SPAYMENT2_CASHCHARGE | payment | UNKNOWN | DEAD | full export ev_f10e43ea… (11,103 functions, 0x401000+): no arm or literal |
| 0x1E20200A | IDC_BUTTON_SPAYMENT2_FREEPASS | payment | UNHANDLED | PORTED | crates/o2jam-shell/src/window.rs coupon_host_arm (state 13, selector 1); exe file 0x4f4ac0 |
| 0x1E20200B | IDC_BUTTON_SPAYMENT2_COUPON | payment | UNHANDLED | PORTED | crates/o2jam-shell/src/window.rs coupon_host_arm (state 13, selector 1); exe file 0x4f4ac0 |
| 0x83200003 | IDC_BUTTON_CHARGECASH_CLOSE | payment | UNKNOWN | ELSEWHERE | file 0x45e4b0 arm: CHARGECASH CLOSE closes the billing sheet |
| 0x19000000 | IDC_STATE_PLANET | planet | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x2D200002 | IDC_BUTTON_SKILLINFO_OK | playing | UNHANDLED | UNPORTED | file 0x45b280 arm: closes the skill-info sheet after playing its cue |
| 0x23200002 | IDC_BUTTON_DQUESTION2_YES | question | UNHANDLED | UNPORTED | file 0x434bd0 arm: accepts or refuses the question dialog |
| 0x23200003 | IDC_BUTTON_DQUESTION2_NO | question | UNHANDLED | UNPORTED | file 0x434bd0 arm: accepts or refuses the question dialog |
| 0x17000000 | IDC_STATE_RESULT | result | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x13000000 | IDC_STATE_ROOM | room | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x1301201D | IDC_BUTTON_SROOM_EXBUTTON3 | room | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/game/mod.rs room row hit on staged EXBUTTON rects; exe file 0x48fd20 range 0x1301201a..0x21 |
| 0x1301201E | IDC_BUTTON_SROOM_EXBUTTON5 | room | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/game/mod.rs room row hit on staged EXBUTTON rects; exe file 0x48fd20 range 0x1301201a..0x21 |
| 0x1301201F | IDC_BUTTON_SROOM_EXBUTTON4 | room | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/game/mod.rs room row hit on staged EXBUTTON rects; exe file 0x48fd20 range 0x1301201a..0x21 |
| 0x13012020 | IDC_BUTTON_SROOM_EXBUTTON6 | room | UNHANDLED | PORTED | crates/o2jam-shell/src/screens/game/mod.rs room row hit on staged EXBUTTON rects; exe file 0x48fd20 range 0x1301201a..0x21 |
| 0x13021016 | IDC_SCROLL_SROOM_CHAT | room | UNHANDLED | UNPORTED | file 0x490690/0x4906f0 arm: steps the room chat viewport on scroll notify 0x13/0x14 |
| 0x13200017 | IDC_BUTTON_SROOM_SCROLLUP | room | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps chat through parent 0x13021016 notify at file 0x490690 |
| 0x13200018 | IDC_BUTTON_SROOM_SCROLLDOWN | room | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps chat through parent 0x13021016 notify at file 0x490690 |
| 0x13200019 | IDC_BUTTON_SROOM_SCROLLBAR | room | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps chat through parent 0x13021016 notify at file 0x490690 |
| 0x1320001A | IDC_BUTTON_SROOM_SCROLLRANGE | room | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps chat through parent 0x13021016 notify at file 0x490690 |
| 0x13200038 | IDC_BUTTON_SROOM_MYCAPSULE | room | UNKNOWN | DEAD | full export ev_f10e43ea… (11,103 functions, 0x401000+): no arm or literal |
| 0x13300015 | IDC_EDIT_SROOM_CHAT | room | UNKNOWN | PORTED | crates/o2jam-shell/src/screens/game/mod.rs typing_on_the_room_scene_fills_the_room_chat_draft; exe file 0x48ef00 |
| 0x13800014 | IDC_LIST_SROOM_CHAT | room | UNKNOWN | PORTED | crates/o2jam-shell/src/screens/paint/chat.rs chat history rows in the staged LIST rect; exe file 0x48e990 |
| 0x24300008 | IDC_EDIT_DCROOM_TITLE | room | UNKNOWN | DEAD | edit: no arm; EXE only creates/reads it at file 0x4351e0/0x459310/0x45b7e0 |
| 0x24300009 | IDC_EDIT_DCROOM_PASSWORD | room | UNKNOWN | DEAD | edit: no arm; EXE only creates/reads it at file 0x4351e0/0x459310/0x45b7e0 |
| 0x2A200004 | IDC_BUTTON_CHANGETITLE_OK | room | UNHANDLED | UNPORTED | file 0x459750 arm: reads the typed title and posts the change-title request |
| 0x2A200005 | IDC_BUTTON_CHANGETITLE_CANCEL | room | UNHANDLED | UNPORTED | file 0x459750 arm: reads the typed title, posts the change request, or closes the sheet |
| 0x2A300003 | IDC_EDIT_CHANGETITLE | room | UNKNOWN | DEAD | edit: no arm; EXE only creates/reads it at file 0x4351e0/0x459310/0x45b7e0 |
| 0x2E200005 | IDC_BUTTON_CHANGENICKNAME_OK | room | UNHANDLED | UNPORTED | file 0x45bd50 arm: validates the typed nickname and posts the change request |
| 0x2E200006 | IDC_BUTTON_CHANGENICKNAME_CANCEL | room | UNHANDLED | UNPORTED | file 0x45bd50 arm: validates the nickname, posts the change request, or closes the sheet |
| 0x2E300002 | IDC_EDIT_CHANGENICKNAME | room | UNKNOWN | DEAD | edit: no arm; EXE only creates/reads it at file 0x4351e0/0x459310/0x45b7e0 |
| 0x85200003 | IDC_BUTTON_CONFERENCE_CLOSE | room | UNKNOWN | ELSEWHERE | file 0x45f4e0 arm: CONFERENCE CLOSE closes the conference sheet |
| 0x16000000 | IDC_STATE_WAIT | waiting | UNKNOWN | DEAD | container self: state-open gate file 0x148a134 drops zero 0xff0000 codes |
| 0x16015024 | IDC_BUTTON_SWAIT_EXTEND3 | waiting | UNHANDLED | UNPORTED | file 0x4b7c60/0x4b8b90 arm: selects a waiting seat row for ready/team actions |
| 0x16015025 | IDC_BUTTON_SWAIT_EXTEND4 | waiting | UNHANDLED | UNPORTED | file 0x4b7c60/0x4b8b90 arm: selects a waiting seat row for ready/team actions |
| 0x16015027 | IDC_BUTTON_SWAIT_EXTEND6 | waiting | UNHANDLED | UNPORTED | file 0x4b7c60/0x4b8b90 arm: selects a waiting seat row for ready/team actions |
| 0x16015028 | IDC_BUTTON_SWAIT_EXTEND7 | waiting | UNHANDLED | UNPORTED | file 0x4b7c60/0x4b8b90 arm: selects a waiting seat row for ready/team actions |
| 0x16015029 | IDC_BUTTON_SWAIT_EXTEND8 | waiting | UNHANDLED | UNPORTED | file 0x4b7c60/0x4b8b90 arm: selects a waiting seat row for ready/team actions |
| 0x1602102A | IDC_SCROLL_SWAIT_CHAT | waiting | UNHANDLED | UNPORTED | file 0x490690/0x4906f0; 0x4b9a10/0x4b9a60 arm: steps the room/waiting chat viewport on scroll notify 0x13/0x14 |
| 0x16200038 | IDC_BUTTON_SWAIT_SCROLLUP | waiting | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps chat through parent 0x1602102a notify at file 0x4b9a10 |
| 0x16200039 | IDC_BUTTON_SWAIT_SCROLLDOWN | waiting | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps chat through parent 0x1602102a notify at file 0x4b9a10 |
| 0x1620003A | IDC_BUTTON_SWAIT_SCROLLBAR | waiting | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps chat through parent 0x1602102a notify at file 0x4b9a10 |
| 0x1620003B | IDC_BUTTON_SWAIT_SCROLLRANGE | waiting | UNKNOWN | DEAD | scrollbar composite child: no arm; EXE steps chat through parent 0x1602102a notify at file 0x4b9a10 |
| 0x16300014 | IDC_EDIT_SWAIT_CHAT | waiting | UNKNOWN | PORTED | crates/o2jam-shell/src/screens/paint/chat.rs chat history rows in the staged LIST rect; exe file 0x4baf10 |
| 0x1680002B | IDC_LIST_SWAIT_CHAT | waiting | UNKNOWN | PORTED | crates/o2jam-shell/src/screens/paint/chat.rs waiting chat history rows; exe file 0x4ba6c0 |

## Summary

Counts per verdict:

| verdict | ids |
|---|---:|
| DEAD | 122 |
| RANGE | 143 |
| ELSEWHERE | 19 |
| UNPORTED | 89 |
| PORTED | 39 |
| **total** | **412** |

Per scene:

| scene | DEAD | RANGE | ELSEWHERE | UNPORTED | PORTED | total |
|---|---:|---:|---:|---:|---:|---:|
| avi | 1 | 0 | 0 | 0 | 0 | 1 |
| channel | 23 | 0 | 3 | 5 | 4 | 35 |
| event | 0 | 0 | 1 | 0 | 0 | 1 |
| item-shop | 15 | 38 | 3 | 0 | 2 | 58 |
| lanking | 37 | 0 | 0 | 0 | 0 | 37 |
| messenger | 15 | 0 | 8 | 43 | 0 | 66 |
| music-select | 2 | 60 | 1 | 17 | 20 | 100 |
| music-shop | 4 | 8 | 0 | 5 | 3 | 20 |
| myroom | 4 | 27 | 0 | 4 | 0 | 35 |
| options | 0 | 10 | 0 | 0 | 0 | 10 |
| password | 1 | 0 | 0 | 0 | 0 | 1 |
| payment | 3 | 0 | 2 | 1 | 2 | 8 |
| planet | 1 | 0 | 0 | 0 | 0 | 1 |
| playing | 0 | 0 | 0 | 1 | 0 | 1 |
| question | 0 | 0 | 0 | 2 | 0 | 2 |
| result | 1 | 0 | 0 | 0 | 0 | 1 |
| room | 10 | 0 | 1 | 5 | 6 | 22 |
| waiting | 5 | 0 | 0 | 6 | 2 | 13 |

## Residual queue

Only `UNPORTED` rows, 89 ids in 20 families. Order follows player traffic: planet/channel dialog first, then room, waiting, MyRoom, shops, options (empty), and Playing last. Sizes are ids per family; no ticket is cut for a verdict outside `UNPORTED`.

| order | family | ids | exe handler | suggested ticket | size |
|---:|---|---|---|---|---:|
| 1 | Channel info mode buttons | `0x8C201011`, `0x8C201012`, `0x8C201013`, `0x8C201014`, `0x8C201015` | FUN_00474630 / FUN_0058c6c0 (files 0x74630, 0x58c6c0) | Port the channel-info mode selector (HARD/NORMAL/EASY/FREE/DRUM) | 5 |
| 2 | Messenger main chrome | `0x86200002`, `0x86200021`, `0x86200022`, `0x86200024`, `0x86200034`, `0x86200035`, `0x86200038`, `0x8620004D`, `0x86201025`, `0x86201026`, `0x8620B027`, `0x8620B028`, `0x8620B029`, `0x8620B02A` | FUN_00461500 plus 0x463a00/0x4684d0/0x468650/0x4688a0/0x471430 (files 0x61500 …) | Wire the messenger main sheet chrome (tabs, note page, send, friend add, close) | 14 |
| 3 | Messenger friend rows | `0x86041003`, `0x86041004`, `0x86041005`, `0x86041006`, `0x86041007`, `0x86041008`, `0x86041009`, `0x8604100A`, `0x8604100B`, `0x8604100C`, `0x8604100D` | FUN_00460730 / FUN_00460f50 / FUN_00462670 (files 0x60730, 0x60f50, 0x62670) | Wire messenger friend-list row presses | 11 |
| 4 | Messenger note rows | `0x86042012`, `0x86042013`, `0x86042014`, `0x86042015`, `0x86042016`, `0x86042017`, `0x86042018`, `0x86042019` | FUN_00461500 (file 0x61500) | Wire messenger note-list row presses | 8 |
| 5 | Messenger note dialog | `0x89200002`, `0x89200003`, `0x89200009`, `0x8920000A` | FUN_00471430 (file 0x71430) | Wire note-dialog close, search focus, reply and save | 4 |
| 6 | Messenger whisper sheet | `0x29200004`, `0x29200005` | FUN_00457970 (file 0x57970) | Wire whisper OK and CANCEL through the existing whisper codec | 2 |
| 7 | Messenger emotion pager | `0x2B200002`, `0x2B200003`, `0x2B200004` | FUN_00459e60 (file 0x59e60) | Wire emotion-sheet close and page turn | 3 |
| 8 | Messenger nickname lookup | `0x2E200004` | FUN_0045bd50 (file 0x5bd50) | Wire nickname-lookup validation and send | 1 |
| 9 | Room identity dialogs | `0x2A200004`, `0x2A200005`, `0x2E200005`, `0x2E200006` | FUN_00459750 / FUN_0045bd50 (files 0x59750, 0x5bd50) | Wire change-title and change-nickname sheet OK/CANCEL | 4 |
| 10 | Room and Waiting chat scroll | `0x13021016`, `0x1602102A` | FUN_00490690 / FUN_004906f0 / FUN_004b9a10 / FUN_004b9a60 | Wire chat-viewport scroll notify on both chat parents | 2 |
| 11 | Waiting seat rows | `0x16015024`, `0x16015025`, `0x16015027`, `0x16015028`, `0x16015029` | FUN_004b7c60 / FUN_004b8b90 (files 0xb7c60, 0xb8b90) | Wire waiting seat-row presses to ready/team actions | 5 |
| 12 | MyRoom gift-view dialog | `0x2C200002`, `0x2C200003`, `0x2C200004`, `0x2C200005` | FUN_0045a430 (file 0x5a430) | Wire the gift-view dialog close, open and pager | 4 |
| 13 | Question2 dialog | `0x23200002`, `0x23200003` | FUN_00434bd0 (file 0x34bd0) | Wire YES/NO on the two-button question dialog | 2 |
| 14 | Music-select playlist sort | `0x2720003B`, `0x2720003C`, `0x2720003D`, `0x2720003E`, `0x2720003F`, `0x27200040`, `0x27200041` | FUN_0043e9b0 -> FUN_0044e4d0 (files 0x3e9b0, 0x4e4d0) | Wire playlist sort columns on the result sheet | 7 |
| 15 | Music-select playlist bulk actions | `0x27200035`, `0x2720003A`, `0x27201038` | FUN_0043e9b0 -> 0x454d40/0x4337c0/0x44ac50 | Wire new-sort, remove-all and check-all on the playlist | 3 |
| 16 | Music-select random mask | `0x2720004E`, `0x2720104F`, `0x27201050`, `0x27201051`, `0x27201052` | FUN_0043e9b0 -> FUN_004337c0 (files 0x3e9b0, 0x337c0) | Wire the random-panel difficulty mask buttons | 5 |
| 17 | Music-select special search keys | `0x2720B082`, `0x2720B083` | FUN_0043e9b0 -> 0x4515a0/0x451c80 | Wire NEW and SPECIAL1 search keys | 2 |
| 18 | Music-shop rank tier | `0x1A201011`, `0x1A201012`, `0x1A201013`, `0x1A201014`, `0x1A201015` | FUN_004ca820 -> FUN_00513c60 (files 0xca820, 0x513c60) | Wire the GOLD/BLACK/BLUE/RED/SILVER rank-table selector | 5 |
| 19 | Payment2 exit | `0x1E200004` | FUN_004f5150 (file 0x4f5150) | Wire the payment2 EXIT web-window close message | 1 |
| 20 | Playing skill-info OK | `0x2D200002` | FUN_0045b280 (file 0x5b280) | Wire skill-info OK close and cue | 1 |

Families 14-17 (the 17 music-select rows) now have per-control
verdicts, EXE descriptions and guards in
`docs/parity/coverage/music-select.md` (#1207). Three rows stay OPEN there
with a named next evidence step: `RANK`/`SORT_NEW` lack staged date fields,
and `SERACH_NEW` lacks the picked-set source behind `DAT_00779530/+0x52`.
The screening verdicts above are kept as the screening-time record; the
coverage ledger is the live status.

### DEAD means no player-reachable input, not "the control is absent"

A `DEAD` row is a control the player cannot reach as an input: no live dispatch arm
reads its code, or the block stages it with a zero rect so no hit area exists. It
does not mean the archive lacks the control. `STATE_CHANNEL` is the clearest case:
its 18 interactive rows are **created** (the state-open gate builds them) with a
zero rect, because the block's bare `BOUND` selects no rect list, and no arm reads
the codes. If a later change gives that block geometry, these rows must be screened
again - the verdict is about reachability, not existence.
