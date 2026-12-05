//! Request contract of the 7.55 embedded-IE surfaces.
//!
//! Two things live here: the request line the exe itself builds for a
//! page-backed surface, and the page-identity test its web controls apply
//! to a finished navigation. The exe never builds the `gameUser_list.asp`
//! URL; that page arrives from the server, and the control only decides
//! what to do once it has loaded. See `docs/web-request-contract.md`.
//!
//! Pinned to OTwo.exe 7.55, 5,029,888 B, SHA-256
//! `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
//! (REA 6.10.1 / Ghidra 12.2). VA minus `0x400000` is the file offset.

/// Navigation prefix of the Room friend-list web control, up to and
/// including its `USER_INDEX_ID=` key.
///
/// `FUN_00495710` (VA `0x495710`, file `0x95710`) copies the literal at
/// VA `0x648398` (file `0x248398`) into the control's navigation string,
/// appends the account user-index text held at VA `0x7689c3`, then one
/// gift arm below. No separator or escaping sits between the two parts.
/// Evidence: `ev_506dd7ad84903af5ef843a27782ae03fc780016388a33259a602728de362d34d`.
pub const ROOM_ROSTER_URL_PREFIX: &str =
    "http://game1.o2jam.com/gamefind_new/gamefine_main.asp?USER_INDEX_ID=";

/// Gift arm taken when the gift container holds no record.
///
/// Literal at VA `0x64837c` (file `0x24837c`); `FUN_00495710` picks it
/// when `(end - begin) / 0x24 == 0`. Evidence:
/// `ev_506dd7ad84903af5ef843a27782ae03fc780016388a33259a602728de362d34d`.
pub const ROOM_ROSTER_GIFT_OFF_SUFFIX: &str = "&GiftOn=F";

/// Gift arm taken when the gift container holds at least one record.
///
/// Literal at VA `0x648388` (file `0x248388`); the same arm as
/// [`ROOM_ROSTER_GIFT_OFF_SUFFIX`], with a nonzero record count.
pub const ROOM_ROSTER_GIFT_ON_SUFFIX: &str = "&GiftOn=T";

/// Byte stride of one gift record in the container the arm counts.
///
/// `FUN_00495710` divides the container span by this stride before it
/// tests for zero, so the flag is "container non-empty", not a wire field.
pub const ROOM_ROSTER_GIFT_ROW_BYTES: usize = 0x24;

/// Inputs the Room friend-list navigation reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoomRosterView {
    /// Account user-index text, copied verbatim by the auth-blob parser
    /// `FUN_005aa8b0` (VA `0x5aa8b0`, file `0x1aa8b0`) from reply field
    /// `5` into the global buffer at VA `0x7689c3` with the string copy
    /// `FUN_005f27f0` (VA `0x5f27f0`, file `0x1f27f0`). The exe appends
    /// it as-is: no percent-encoding and no integer formatting. Evidence:
    /// `ev_8feb687654315a658bfbf39707072e202da0c3a07d0e2428e206d79319f5328d`,
    /// `ev_80ca3c522d29586345d3472e2b1403603ae387b20913a9d561761982372fbe5e`,
    /// `ev_eb7d1b50e84a6660a7e06ca41dccced959ccc068c7da0f1d77467d4c6eee0b74`.
    pub user_index: String,
    /// Gift records the client holds; the exe compares the container
    /// span over [`ROOM_ROSTER_GIFT_ROW_BYTES`] against zero.
    pub gift_rows: usize,
}

impl RoomRosterView {
    /// Whether the navigation carries the gift-on arm.
    #[must_use]
    pub const fn gift_pending(&self) -> bool {
        self.gift_rows != 0
    }

    /// The navigation string this view produces.
    #[must_use]
    pub fn request(&self) -> RoomRosterWebRequest {
        let gift_suffix = if self.gift_pending() {
            ROOM_ROSTER_GIFT_ON_SUFFIX
        } else {
            ROOM_ROSTER_GIFT_OFF_SUFFIX
        };
        RoomRosterWebRequest {
            url: format!(
                "{}{}{}",
                ROOM_ROSTER_URL_PREFIX, self.user_index, gift_suffix
            ),
        }
    }
}

/// The one navigation string the Room friend-list control receives.
///
/// This arm passes no form body: `FUN_00495710` hands the control a null
/// second string, so every value travels in the URL and no
/// `Content-Type` header is added. Evidence:
/// `ev_506dd7ad84903af5ef843a27782ae03fc780016388a33259a602728de362d34d`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoomRosterWebRequest {
    /// Full navigation target, `USER_INDEX_ID` first and `GiftOn` last.
    pub url: String,
}

impl From<&RoomRosterView> for RoomRosterWebRequest {
    fn from(view: &RoomRosterView) -> Self {
        view.request()
    }
}

/// Page name the web controls recognise as the room user list.
///
/// Bare suffix literal at VA `0x64df20` (file `0x24df20`): no host, path
/// or query follows it. Its only code references are the two page
/// comparators `FUN_0057f690` (VA `0x57f690`, file `0x17f690`) and
/// `FUN_00580d70` (VA `0x580d70`, file `0x180d70`). Evidence:
/// `ev_a7e4041684f3af7c67bd102f2ce157bc08b14550e2bfc7c6fcf441ec0bae7a0b`,
/// `ev_fd660489aaaab606a846989f8e7cb207792e25b7f2c12dd1481e215e719553c9`.
pub const GAME_USER_LIST_PAGE_SUFFIX: &str = "gameUser_list.asp";

/// Page script the controls call once that page finishes loading.
///
/// `FUN_0057fc50` (VA `0x57fc50`, file `0x17fc50`) resolves this name
/// through the document script interface and calls it with no argument;
/// literal at VA `0x64df5c` (file `0x24df5c`), in the same `.rdata`
/// cluster as the page suffix. Reached from the navigation-complete arm
/// `FUN_0057f6c0` (VA `0x57f6c0`, file `0x17f6c0`) through `FUN_0057fd60`
/// (VA `0x57fd60`, file `0x17fd60`) when the page comparator set the
/// recognition flag. Evidence:
/// `ev_5a9184b1fccffc42efb02faccd2691eac8749b5b47167ccaa496190df3c3a175`,
/// `ev_925616b3ac56669a52c3ad1a5076970f3f40160db67524adedab636fc47f367c`,
/// `ev_3503331f01ce508a9aec963f8bdf3a3f51e9d7a4016829198707a2ea50ba0da6`,
/// `ev_2890aeeaad8ff7c47d09e57ba1ca278266e3325ca309e88499ebdf0c904bde9b`.
pub const USER_LIST_REFRESH_SCRIPT: &str = "ReloadConnUserList";

/// Whether a navigated URL is the room user list page.
///
/// The comparators run the case-sensitive substring helper `FUN_005f7310`
/// (VA `0x5f7310`, file `0x1f7310`) over the whole address, so any host,
/// path or query matches as long as the page name appears. Evidence:
/// `ev_1b69611d322857013d298016dbff8a96efcb0664a088bdaa771e00cb9521a61c`,
/// `ev_8f0c84b9ea7c41134c4a93b2d4d2da879ae810954d8003c2f2f505796bfbdeb8`.
#[must_use]
pub fn is_game_user_list_page(target: &str) -> bool {
    target.contains(GAME_USER_LIST_PAGE_SUFFIX)
}

/// Page the Payment2 state-13 hub opens when its page selector word is
/// zero: the Jamcard check surface.
///
/// `FUN_004f4bd0` (VA `0x4f4bd0`, file `0xf4bd0`) copies this literal,
/// then [`USER_INDEX_ID_KEY`], then the account-index text at
/// VA `0x7689c3`. The literal at VA `0x64b87c` (file `0x24b87c`) ends
/// in `?`, so the query is opened by the two appended parts, never by
/// the literal alone. The sibling re-navigation `FUN_004f4ac0`
/// (VA `0x4f4ac0`, file `0xf4ac0`) picks the same literal for control
/// `0x1e20200a`. Evidence:
/// `ev_79057115f2299e415e8f37b31c99bde3c7be770faa08c83e468db729eade048b`.
pub const JAMCARD_PAGE_URL_PREFIX: &str = "http://game1.o2jam.com/client/jamcard.asp?";

/// Account-index key every page builder appends before the index text.
///
/// Literal at VA `0x6466c0` (file `0x2466c0`), immediately before the
/// five cash-bill URL literals. `FUN_004f4bd0` appends it for the
/// Jamcard page and `FUN_004f38b0` (VA `0x4f38b0`, file `0xf38b0`) for
/// the payment and gift pages, so one key serves the family. The value
/// that follows is copied byte for byte: no percent-escaping and no
/// integer formatting. Evidence:
/// `ev_2bbbe0eb0c6c463b1d532b2a8bb1f2f447c9022d5c99e37618730af60596c2d9`.
pub const USER_INDEX_ID_KEY: &str = "USER_INDEX_ID=";

/// Inputs the Jamcard page open reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JamcardPageView {
    /// Account user-index text, copied verbatim by the auth-blob parser
    /// `FUN_005aa8b0` (VA `0x5aa8b0`, file `0x1aa8b0`) from reply field
    /// `5` into the global buffer at VA `0x7689c3`. The Jamcard arm
    /// reads that buffer directly, as the Room roster arm does.
    pub user_index: String,
}

impl JamcardPageView {
    /// The navigation string this view produces.
    #[must_use]
    pub fn request(&self) -> JamcardPageOpen {
        JamcardPageOpen {
            url: format!(
                "{}{}{}",
                JAMCARD_PAGE_URL_PREFIX, USER_INDEX_ID_KEY, self.user_index
            ),
        }
    }
}

/// The one navigation string the Jamcard web host receives.
///
/// This arm passes the calling object's own string member as the
/// second navigation argument, not a page parameter: whether that
/// member is empty at run time is not pinned, so this client builds
/// the URL arm only and claims no `Content-Type` body. `FUN_0057dac0`
/// (VA `0x57dac0`, file `0x17dac0`) creates the `WebCtrl32` host from
/// the rectangle, this URL and that second string; `FUN_0057de00`
/// (VA `0x57de00`, file `0x17de00`) turns a non-empty second string
/// into a POST with `Content-Type: application/x-www-form-urlencoded`.
/// Evidence:
/// `ev_1b9a175d82209b03aa973faa6b60d5026531df8d0267d55fa151a4358f4d288a`,
/// `ev_8f0ce37a1c7c80ef82f63dd6ce7565dae4b4922305607a374b178b38732088ca`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JamcardPageOpen {
    /// Full navigation target, the page literal first and the index
    /// text last.
    pub url: String,
}

impl From<&JamcardPageView> for JamcardPageOpen {
    fn from(view: &JamcardPageView) -> Self {
        view.request()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // tier 0 seam: the exe's web host is dead, so nothing in this client
    // mounts the page; the pinned builder math is the whole behavior.
    // `FUN_00495710` VA `0x495710` / file `0x95710`,
    // `ev_506dd7ad84903af5ef843a27782ae03fc780016388a33259a602728de362d34d`.
    #[test]
    fn room_roster_request_names_the_exe_page_and_account_index_tier0() {
        let view = RoomRosterView {
            user_index: "12345".to_owned(),
            gift_rows: 0,
        };
        assert_eq!(
            view.request().url,
            "http://game1.o2jam.com/gamefind_new/gamefine_main.asp?USER_INDEX_ID=12345&GiftOn=F",
            "the navigation must be the pinned prefix, the index text and the gift arm, in that order"
        );
        assert_eq!(
            RoomRosterWebRequest::from(&view).url,
            view.request().url,
            "the From impl must produce the same navigation string"
        );
    }

    // tier 0 seam: `FUN_004f4bd0` VA `0x4f4bd0` / file `0xf4bd0` appends the
    // shared index key to the Jamcard literal and then the index text, so
    // the page open is one query parameter and nothing else. Evidence:
    // `ev_79057115f2299e415e8f37b31c99bde3c7be770faa08c83e468db729eade048b`,
    // `ev_2bbbe0eb0c6c463b1d532b2a8bb1f2f447c9022d5c99e37618730af60596c2d9`.
    #[test]
    fn jamcard_page_open_appends_the_shared_index_key_verbatim_tier0() {
        let view = JamcardPageView {
            user_index: "12345".to_owned(),
        };
        assert_eq!(
            view.request().url,
            "http://game1.o2jam.com/client/jamcard.asp?USER_INDEX_ID=12345",
            "the page literal, the shared key and the index text must join in that order"
        );
        assert_eq!(
            JamcardPageOpen::from(&view).url,
            view.request().url,
            "the From impl must produce the same navigation string"
        );
        assert_eq!(
            JAMCARD_PAGE_URL_PREFIX, "http://game1.o2jam.com/client/jamcard.asp?",
            "the exe literal ends in a question mark, not in an ampersand"
        );
        assert_eq!(
            USER_INDEX_ID_KEY, "USER_INDEX_ID=",
            "the shared key carries its own equals sign and no trailing separator"
        );
        let spaced = JamcardPageView {
            user_index: "12 34".to_owned(),
        };
        assert_eq!(
            spaced.request().url,
            "http://game1.o2jam.com/client/jamcard.asp?USER_INDEX_ID=12 34",
            "the exe copies the index text verbatim, so a port must not percent-escape it"
        );
        assert_eq!(
            view.request().url,
            crate::wallet::BillingWebPage::JamCard.url("12345"),
            "the Jamcard page open and the pinned wallet row must name one URL"
        );
    }

    // tier 0 seam: `FUN_00495710` VA `0x495710` divides the gift container
    // span by its `0x24` stride and tests for zero, so an empty container
    // sends the off arm. Evidence:
    // `ev_506dd7ad84903af5ef843a27782ae03fc780016388a33259a602728de362d34d`.
    #[test]
    fn room_roster_gift_arm_follows_the_exe_record_count_tier0() {
        let with_gift = RoomRosterView {
            user_index: "7".to_owned(),
            gift_rows: 1,
        };
        assert_eq!(
            with_gift.request().url,
            "http://game1.o2jam.com/gamefind_new/gamefine_main.asp?USER_INDEX_ID=7&GiftOn=T",
            "one gift record must select the gift-on arm and close the URL"
        );
        assert!(with_gift.gift_pending());
        assert_eq!(ROOM_ROSTER_GIFT_ROW_BYTES, 0x24);
        assert_eq!(
            RoomRosterView::default().request().url,
            "http://game1.o2jam.com/gamefind_new/gamefine_main.asp?USER_INDEX_ID=&GiftOn=F",
            "an unstaged view keeps the empty value the exe would copy from an empty buffer"
        );
    }

    // tier 0 seam: the exe's comparators `FUN_0057f690` VA `0x57f690` / file
    // `0x17f690` and `FUN_00580d70` VA `0x580d70` / file `0x180d70` search the
    // whole address with `FUN_005f7310`, so the match is a case-sensitive
    // substring of the whole address. Evidence:
    // `ev_8f0c84b9ea7c41134c4a93b2d4d2da879ae810954d8003c2f2f505796bfbdeb8`.
    #[test]
    fn game_user_list_page_identity_is_a_case_sensitive_substring_test_tier0() {
        assert!(
            !is_game_user_list_page("http://game1.o2jam.com/gamefind_new/GAMEUSER_LIST.ASP"),
            "the exe helper is case-sensitive, so the upper-case page name must not match"
        );
        assert!(
            !is_game_user_list_page("http://game1.o2jam.com/gamemusic/gamemusic.asp"),
            "another page must not be mistaken for the user list"
        );
        assert!(
            is_game_user_list_page("http://game1.o2jam.com/gamefind_new/gameUser_list.asp?page=2"),
            "a full address carrying the page name must be recognised"
        );
        assert_eq!(
            GAME_USER_LIST_PAGE_SUFFIX, "gameUser_list.asp",
            "the pinned page name is the exe's mixed-case literal"
        );
    }
}
