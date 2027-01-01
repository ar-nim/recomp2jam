//! Universal control-record rendering machine.
//!
//! Mirrors the exe's 0x11c-byte control record (`FUN_005f27f0` fills it,
//! `FUN_0048b2d0` creates; VA = file + 0x400000). Every staged control
//! carries: code, rect, sprite, frame word, visibility word. Painters walk
//! the staged records in insertion order through [`paint_controls`]; the
//! per-record frame is resolved by [`resolve_frame`] (rest = sheet record,
//! hover = body frame 0 full colour, active = frame 1; `docs/hover.md`).
//!
//! Evidence: hover behaviour pinned in `docs/hover.md` (rest/hover/active
//! three-state button language). Record layout pinned by the exe's
//! 0x11c-byte record cited in `docs/pins` and the census doc.

use o2jam_render::Frame;

/// What a record paints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlKind {
    /// Sprite blit (the common button/body case).
    Sprite,
    /// Digit run (score/counter).
    Digit,
    /// Gauge / fill bar.
    Gauge,
}

/// One control record, mirroring the exe's 0x11c-byte record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlRecord {
    /// Control code (the exe's id word, e.g. `0x19201002`).
    pub code: u32,
    /// Native rect `(x, y, w, h)` in 800x600 space.
    pub rect: (i32, i32, i32, i32),
    /// Archive sprite name, when the record carries art.
    pub sprite: Option<String>,
    /// Rest frame index stored in the record (sheet record).
    pub frame: u16,
    /// Visibility word: `true` paints.
    pub visible: bool,
    /// Paint kind.
    pub kind: ControlKind,
}

impl ControlRecord {
    /// Build a record.
    #[must_use]
    pub fn new(
        code: u32,
        rect: (i32, i32, i32, i32),
        sprite: Option<String>,
        frame: u16,
        visible: bool,
        kind: ControlKind,
    ) -> Self {
        Self {
            code,
            rect,
            sprite,
            frame,
            visible,
            kind,
        }
    }
}

/// Resolve the frame index to paint for `record`.
///
/// Rule table (port of the exe's hover arms; `docs/hover.md`):
/// - active control -> body frame 1
/// - hovered control -> body frame 0 (full colour)
/// - otherwise -> the record's stored frame (rest = sheet record)
pub fn resolve_frame(
    record: &ControlRecord,
    hovered_code: Option<u32>,
    active_code: Option<u32>,
) -> u16 {
    if active_code == Some(record.code) {
        1
    } else if hovered_code == Some(record.code) {
        0
    } else {
        record.frame
    }
}

/// Walk `records` in insertion order, painting each visible one through
/// `paint`. Z-order falls out of staging order.
pub fn paint_controls<F>(frame: &mut Frame<'_>, records: &[ControlRecord], mut paint: F)
where
    F: FnMut(&mut Frame<'_>, &ControlRecord),
{
    for record in records {
        if record.visible {
            paint(frame, record);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(code: u32, frame: u16) -> ControlRecord {
        ControlRecord::new(code, (0, 0, 10, 10), None, frame, true, ControlKind::Sprite)
    }

    /// CONFIRMED: active frame 1 wins over hover and rest. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: control-record frame resolver (docs/hover.md).
    #[test]
    fn resolve_frame_active_wins() {
        let r = rec(1, 0);
        assert_eq!(resolve_frame(&r, Some(1), Some(1)), 1);
    }

    /// CONFIRMED: hover selects body frame 0. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: control-record frame resolver (docs/hover.md).
    #[test]
    fn resolve_frame_hover_restores_frame_zero() {
        let r = rec(2, 0);
        assert_eq!(resolve_frame(&r, Some(2), None), 0);
    }

    /// CONFIRMED: rest keeps the stored record frame. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: control-record frame resolver (docs/hover.md).
    #[test]
    fn resolve_frame_rest_keeps_stored() {
        let r = rec(3, 2);
        assert_eq!(resolve_frame(&r, None, None), 2);
    }

    /// CONFIRMED: paint_controls paints only visible records in insertion order. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: record walk order.
    #[test]
    fn paint_controls_skips_invisible_and_keeps_order() {
        let mut seen = Vec::new();
        let records = vec![
            ControlRecord::new(1, (0, 0, 1, 1), None, 0, true, ControlKind::Sprite),
            ControlRecord::new(2, (0, 0, 1, 1), None, 0, false, ControlKind::Sprite),
            ControlRecord::new(3, (0, 0, 1, 1), None, 0, true, ControlKind::Sprite),
        ];
        let mut frame_buf = vec![0u32; 4];
        let mut frame = Frame {
            buf: &mut frame_buf,
            w: 2,
            h: 2,
        };
        paint_controls(&mut frame, &records, |_, r| seen.push(r.code));
        assert_eq!(seen, vec![1, 3]);
    }
}
