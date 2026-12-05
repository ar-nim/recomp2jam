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

use crate::shop::{
    BillingPage, ItemPurchaseQuery, ItemPurchaseWebRequest, CASH_CHARGE_HOSTS, WEB_FORM_METHOD,
};
use crate::wallet::{BillingPublisher, BillingWebPage};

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
/// one: the coupon entry page.
///
/// `FUN_004f4bd0` (VA `0x4f4bd0`, file `0xf4bd0`) appends this literal
/// (VA `0x64b844`, file `0x24b844`) to the shared index key and then the
/// index text, so the coupon query opens on the literal's own `?`. It is
/// the same arm and the same join as the Jamcard page beside it.
/// Evidence:
/// `ev_0f4801dce99fa1415203fcc0515c7c0b5d8acf142540c536d74a31b67093a618`.
pub const COUPON_PAGE_URL_PREFIX: &str = "http://o2jam.nopp.co.kr/client/coupon2/coupon.phtml?";

/// Bingo event page target: the 2009-01-01 event literal, ending in `?`.
///
/// `FUN_0045ea60` (VA `0x45ea60`, file `0x5ea60`) passes this literal,
/// VA `0x646888` (file `0x246888`), as the navigation URL and the
/// `USER_INDEX_ID=` text as the second navigation string, which
/// `FUN_0057de00` turns into a form POST. Nothing is appended to the
/// URL itself: the query stays empty. Evidence:
/// `ev_17e88c82bac3356d6695bccb5ac7ca212b1bc82e5d710f9a6f8de627e08484da`.
pub const BINGO_PAGE_URL: &str = "http://o2jam.nopp.co.kr/client/event/2009/01/01_bingo/index.asp?";

/// In-game 1:1 Q&A page target, the same literal-URL plus form-body arm.
///
/// `FUN_0045f190` (VA `0x45f190`, file `0x5f190`) passes the literal at
/// VA `0x64695c` (file `0x24695c`) as the URL and the index text as the
/// body. Evidence:
/// `ev_e46507c8658f220f07821384780afc9eae7b6d825c533b9a91bf693cea4ff623`.
pub const IN_GAME_QUESTION_PAGE_URL: &str =
    "http://o2jam.nopp.co.kr/client/mtm/ingame_1n1qna01.phtml?";

/// Hot-time event page target: one bare literal, no query and no body.
///
/// Both builders pass this string as the URL and a null second string,
/// so the request carries no parameter at all: `FUN_004c1b90`
/// (VA `0x4c1b90`, file `0xc1b90`) on its zero-selector arm and
/// `FUN_004f5730` (VA `0x4f5730`, file `0xf5730`), its re-open caller.
/// Literal VA `0x64a284` (file `0x24a284`). Evidence:
/// `ev_64c08939b14dde0875dc89c4575816037088b50a8a9b6bcbadf9a0db546e1ef6`,
/// `ev_9a5aae5f337c6348cc8730891bc3cacebc75b88d60bd9537717044d88f4d5eb3`.
pub const HOT_TIME_PAGE_URL: &str = "http://o2jam.nopp.co.kr/client/event/2009/06_moa/hot_time.php";

/// Event-ticket page prefix: literal and index key in one string.
///
/// The literal at VA `0x64a2d0` (file `0x24a2d0`) already ends in
/// `USER_INDEX_ID=`, so the armed arm (`FUN_004c1b90`, nonzero
/// selector) appends only the index text, then [`TICKET_TITLE_KEY`] and
/// the title. The whole line stays in the URL; the same arm passes a
/// null second string. Evidence:
/// `ev_64c08939b14dde0875dc89c4575816037088b50a8a9b6bcbadf9a0db546e1ef6`.
pub const TICKET_ADD_PAGE_URL_PREFIX: &str =
    "http://o2jam.nopp.co.kr/client/event/2009/06_moa/ticket_add.php?USER_INDEX_ID=";

/// Title key of the event-ticket line, literal VA `0x64a2c4`
/// (file `0x24a2c4`).
///
/// `FUN_004c1b90` appends it after the index text and then copies the
/// title byte for byte with no percent-escaping, so a title containing
/// `&` or a space travels raw. Evidence:
/// `ev_64c08939b14dde0875dc89c4575816037088b50a8a9b6bcbadf9a0db546e1ef6`.
pub const TICKET_TITLE_KEY: &str = "&title=";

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

/// One page request as the exe's host hands it to the embedded browser.
///
/// The host's rule is binary (`FUN_0057de00`, VA `0x57de00`, file
/// `0x17de00`): a null or empty second navigation string navigates to the
/// target as it stands, and a non-empty one becomes a form POST that
/// carries that string as the body plus the single header at
/// [`WEB_FORM_HEADER`]. The window arm `FUN_0057e240` (VA `0x57e240`, file
/// `0x17e240`) calls it with the target first and the second string after
/// it, on `WM_CREATE` and again on the re-navigate message `0x9093`, and
/// the host creator `FUN_0057dac0` (VA `0x57dac0`, file `0x17dac0`) is
/// what lays those two strings out. Evidence:
/// `ev_e52efeadcf1d9da64ccc6fe6905b815c6ea935932786ffebb2337e7799bfe2d6`,
/// `ev_968fadaece81a1f01f13f2acb1cda8921ea3d44a03581b81ef56121b24e0b74f`,
/// `ev_742d04148acd8c5aa09af226bc6c763d47c0a618175c4f33a8f89493531d85a7`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageRequest {
    /// Navigation target, exactly as the exe's string builder leaves it.
    pub target: String,
    /// Form body; `None` when the arm passes no second string.
    pub body: Option<String>,
}

impl PageRequest {
    /// An arm that passes no second string, so nothing rides in a body.
    #[must_use]
    pub fn navigation(target: String) -> Self {
        Self { target, body: None }
    }

    /// An arm whose second string is the form body.
    #[must_use]
    pub fn form(target: String, body: String) -> Self {
        Self {
            target,
            body: Some(body),
        }
    }

    /// Method the host's form rule implies for this arm.
    #[must_use]
    pub fn method(&self) -> &'static str {
        if self.body.is_some() {
            WEB_FORM_METHOD
        } else {
            "GET"
        }
    }
}

/// The four page arms the pinned event and help notices open.
///
/// Two arms put `USER_INDEX_ID=` in the form body, one carries no
/// parameter at all, and the armed Result arm builds its whole query into
/// the target. Naming them together keeps one builder responsible for the
/// join each arm uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventPage {
    /// `FUN_0045ea60`: the 2009 bingo event.
    Bingo,
    /// `FUN_0045f190`: the in-game 1:1 Q&A page.
    InGameQuestion,
    /// `FUN_004c1b90` zero-selector arm and `FUN_004f5730`.
    HotTime,
    /// `FUN_004c1b90` armed selector arm.
    TicketAdd,
}

impl EventPage {
    /// Every arm, in the order the audit lists them.
    pub const ALL: [Self; 4] = [
        Self::Bingo,
        Self::InGameQuestion,
        Self::HotTime,
        Self::TicketAdd,
    ];

    /// Literal target of this arm, without any parameter appended.
    #[must_use]
    pub const fn target(self) -> &'static str {
        match self {
            Self::Bingo => BINGO_PAGE_URL,
            Self::InGameQuestion => IN_GAME_QUESTION_PAGE_URL,
            Self::HotTime => HOT_TIME_PAGE_URL,
            Self::TicketAdd => TICKET_ADD_PAGE_URL_PREFIX,
        }
    }

    /// The request this arm builds for one account index and title.
    ///
    /// Only the ticket arm reads the title, and only the two form arms
    /// read the index as a body value. Every part is appended verbatim:
    /// no arm percent-escapes, so a title carrying `&` or a space lands
    /// raw in the ticket query.
    #[must_use]
    pub fn request(self, user_index: &str, title: &str) -> PageRequest {
        match self {
            Self::Bingo => PageRequest::form(
                BINGO_PAGE_URL.to_owned(),
                format!("{USER_INDEX_ID_KEY}{user_index}"),
            ),
            Self::InGameQuestion => PageRequest::form(
                IN_GAME_QUESTION_PAGE_URL.to_owned(),
                format!("{USER_INDEX_ID_KEY}{user_index}"),
            ),
            Self::HotTime => PageRequest::navigation(HOT_TIME_PAGE_URL.to_owned()),
            Self::TicketAdd => PageRequest::navigation(format!(
                "{TICKET_ADD_PAGE_URL_PREFIX}{user_index}{TICKET_TITLE_KEY}{title}"
            )),
        }
    }
}

/// Navigation target of one cash-charge page, by publisher.
///
/// `FUN_0045e010` (VA `0x45e010`, file `0x5e010`) switches on the
/// publisher word `DAT_00768b7c` and appends the matching literal to the
/// navigation string: case `0` is nopp, then pdbox, gameon.nate and
/// gameangel, and case `4` is monawa. A word outside `0..=4` appends no
/// literal at all, so the host is created with an empty address and
/// nothing loads. The literals are the pinned
/// [`CASH_CHARGE_HOSTS`] rows. Evidence:
/// `ev_c0173d8cb413f497635a27dc29ebbfd418623f969ebc0e5efbca5d9dc30e49cd`.
const fn cash_charge_target(publisher: BillingPublisher) -> &'static str {
    let switch_index = match publisher {
        BillingPublisher::Nopp => 0,
        BillingPublisher::Pdbox => 1,
        BillingPublisher::GameOnNate => 2,
        BillingPublisher::GameAngel => 3,
        BillingPublisher::Monawa => 4,
    };
    CASH_CHARGE_HOSTS[switch_index]
}

/// The request one billing page's exe arm builds for one account index.
///
/// The arms split by join, and the split is the exe's, not ours: the two
/// `np/billing/` pages and every cash-bill host append
/// [`USER_INDEX_ID_KEY`] to the **form body** and leave the literal's own
/// trailing `?` as the whole query (`FUN_004f38b0`, VA `0x4f38b0`, file
/// `0xf38b0`, and `FUN_0045e010`), while the Jamcard and coupon arms
/// append it to the **URL** after their `?` literal (`FUN_004f4bd0`, VA
/// `0x4f4bd0`, file `0xf4bd0`). The item-purchase body continues with the
/// bag pairs of [`ItemPurchaseWebRequest`] when the client holds any.
/// Evidence:
/// `ev_1ca32becf0d72b08cd36d67cc15252d2ebd22bade632d73215216b3f71d7af32`,
/// `ev_ce6306768cd9e949198794feee3ace0f8977e0e854379c0d6fa57be9125a2248`,
/// `ev_79057115f2299e415e8f37b31c99bde3c7be770faa08c83e468db729eade048b`.
#[must_use]
pub fn billing_page_request(page: BillingWebPage, user_index: &str) -> PageRequest {
    match page {
        BillingWebPage::Payment | BillingWebPage::GiftInput => {
            let billing_page = if page == BillingWebPage::Payment {
                BillingPage::Payment
            } else {
                BillingPage::Gift
            };
            let query = ItemPurchaseQuery {
                user_index_id: user_index.to_owned(),
                bag: Vec::new(),
            };
            let built = ItemPurchaseWebRequest::from_query_and_page(&query, billing_page);
            PageRequest::form(built.url, built.form_body)
        }
        BillingWebPage::CashBill(publisher) => PageRequest::form(
            cash_charge_target(publisher).to_owned(),
            format!("{USER_INDEX_ID_KEY}{user_index}"),
        ),
        BillingWebPage::JamCard => PageRequest::navigation(format!(
            "{JAMCARD_PAGE_URL_PREFIX}{USER_INDEX_ID_KEY}{user_index}"
        )),
        BillingWebPage::Coupon => PageRequest::navigation(format!(
            "{COUPON_PAGE_URL_PREFIX}{USER_INDEX_ID_KEY}{user_index}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // tier 0 seam: the exe's web host is dead, so nothing in this client
    // mounts a page; the pinned builder math is the whole behavior. The two
    // form arms pass a non-empty second navigation string, which makes a
    // POST whose body carries the index, while the two Result and event arms
    // keep `USER_INDEX_ID` in the URL or pass none at all. `FUN_0045ea60`
    // VA `0x45ea60`, `FUN_0045f190` VA `0x45f190`, `FUN_004c1b90` VA
    // `0x4c1b90`, `FUN_0057de00` VA `0x57de00`. Evidence:
    // `ev_17e88c82bac3356d6695bccb5ac7ca212b1bc82e5d710f9a6f8de627e08484da`,
    // `ev_e46507c8658f220f07821384780afc9eae7b6d825c533b9a91bf693cea4ff623`,
    // `ev_64c08939b14dde0875dc89c4575816037088b50a8a9b6bcbadf9a0db546e1ef6`.
    #[test]
    fn event_pages_join_the_index_the_way_each_exe_arm_does_tier0() {
        let bingo = EventPage::Bingo.request("12345", "");
        assert_eq!(
            bingo.target, "http://o2jam.nopp.co.kr/client/event/2009/01/01_bingo/index.asp?",
            "the bingo arm appends nothing to its literal URL"
        );
        assert_eq!(
            bingo.body.as_deref(),
            Some("USER_INDEX_ID=12345"),
            "the bingo index travels in the form body the arm passes"
        );
        assert_eq!(bingo.method(), "POST");

        let qna = EventPage::InGameQuestion.request("12345", "");
        assert_eq!(
            qna.target,
            "http://o2jam.nopp.co.kr/client/mtm/ingame_1n1qna01.phtml?"
        );
        assert_eq!(qna.body.as_deref(), Some("USER_INDEX_ID=12345"));
        assert_eq!(qna.method(), "POST");

        let hot_time = EventPage::HotTime.request("12345", "");
        assert_eq!(
            hot_time.target, "http://o2jam.nopp.co.kr/client/event/2009/06_moa/hot_time.php",
            "the hot-time arm appends no parameter at all"
        );
        assert_eq!(hot_time.body, None, "the hot-time arm passes no body");
        assert_eq!(hot_time.method(), "GET");

        let ticket = EventPage::TicketAdd.request("12345", "Bingo Day");
        assert_eq!(
            ticket.target,
            "http://o2jam.nopp.co.kr/client/event/2009/06_moa/ticket_add.php?USER_INDEX_ID=12345&title=Bingo Day",
            "the ticket arm builds its whole query into the target"
        );
        assert_eq!(ticket.body, None, "the ticket arm passes no body");
        assert_eq!(ticket.method(), "GET");
    }

    // tier 0 seam: the exe's web host is dead, so the join each arm uses is
    // the whole behavior. The payment, gift and cash-bill arms put the key in
    // the form body while the Jamcard and coupon arms put it in the URL after
    // their own `?`. `FUN_004f38b0` VA `0x4f38b0`, `FUN_0045e010` VA
    // `0x45e010`, `FUN_004f4bd0` VA `0x4f4bd0`. Evidence:
    // `ev_1ca32becf0d72b08cd36d67cc15252d2ebd22bade632d73215216b3f71d7af32`,
    // `ev_c0173d8cb413f497635a27dc29ebbfd418623f969ebc0e5efbca5d9dc30e49cd`.
    #[test]
    fn billing_page_request_splits_url_and_body_where_the_exe_splits_them_tier0() {
        let payment = billing_page_request(BillingWebPage::Payment, "7");
        assert_eq!(
            payment.target, "http://game1.o2jam.com/np/billing/payment/payment_input.aspx?",
            "the payment literal keeps its own question mark and no query"
        );
        assert_eq!(payment.body.as_deref(), Some("USER_INDEX_ID=7"));
        assert_eq!(payment.method(), "POST");

        let gift = billing_page_request(BillingWebPage::GiftInput, "7");
        assert_eq!(
            gift.target,
            "http://game1.o2jam.com/np/billing/gift/gift_input.aspx?"
        );
        assert_eq!(gift.body.as_deref(), Some("USER_INDEX_ID=7"));

        let nopp = billing_page_request(BillingWebPage::CashBill(BillingPublisher::Nopp), "7");
        assert_eq!(
            nopp.target, "http://o2jam.nopp.co.kr/client/cash_bill/index.phtml?",
            "publisher word zero names the nopp host"
        );
        assert_eq!(nopp.body.as_deref(), Some("USER_INDEX_ID=7"));
        let monawa = billing_page_request(BillingWebPage::CashBill(BillingPublisher::Monawa), "7");
        assert_eq!(
            monawa.target, "http://o2jam.monawa.com/client/cash_bill/index.phtml?",
            "publisher word four names the monawa host"
        );

        let jamcard = billing_page_request(BillingWebPage::JamCard, "7");
        assert_eq!(
            jamcard.target,
            "http://game1.o2jam.com/client/jamcard.asp?USER_INDEX_ID=7"
        );
        assert_eq!(jamcard.body, None);
        assert_eq!(jamcard.method(), "GET");

        let coupon = billing_page_request(BillingWebPage::Coupon, "7");
        assert_eq!(
            coupon.target,
            "http://o2jam.nopp.co.kr/client/coupon2/coupon.phtml?USER_INDEX_ID=7"
        );
        assert_eq!(coupon.body, None);

        let spaced = billing_page_request(BillingWebPage::Payment, "7 8");
        assert_eq!(
            spaced.body.as_deref(),
            Some("USER_INDEX_ID=7 8"),
            "the exe copies the index text verbatim, so no arm percent-escapes"
        );
    }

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
            billing_page_request(BillingWebPage::JamCard, "12345").target,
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
