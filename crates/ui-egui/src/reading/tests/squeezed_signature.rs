// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! A signature in a table: a logo in a column of its own, the address beside it, each column
//! with its width in pixels. In a pane a little narrower than the table the logo gives way first,
//! and with the message's text zoomed its columns grow with it, so the address keeps its lines.

use super::super::images::Pictures;
use super::super::layout::{ItemKind, Laid};
use super::super::view::Doc;
use super::{html_message, in_frame, lay_out, text_of};

const SIGNATURE: &str = r#"<table style="width: 0px; table-layout: fixed; border-collapse: collapse;"><tbody><tr>
<td style="border-right: 1px solid rgb(128, 128, 128); vertical-align: top; width: 378px;"><div style="padding-right: 7px; padding-left: 7px;"><p style="margin: 0px;"><img src="cid:image001.png@01DC3A1B.5F0C2E40" width="356" height="92" style="width: 356px; height: 92px;"></p></div></td>
<td style="border-left: 1px solid rgb(128, 128, 128); vertical-align: top; width: 247px;"><div style="padding-right: 7px; padding-left: 7px;"><p style="margin: 0px;">Lumen Works Example Group Oy</p><p style="margin: 0px;">Harbour Road 7, Saltmarsh</p></div></td>
</tr></tbody></table>"#;

fn picture_width(laid: &Laid) -> f32 {
    laid.items.iter().find(|i| matches!(i.kind, ItemKind::Picture(_))).map(|i| i.rect.width()).unwrap_or_else(|| panic!("no picture"))
}

#[test]
fn the_logo_gives_way_before_the_address_wraps() {
    in_frame(false, |ctx| {
        let m = html_message(1, ("Avery Quinn", "avery@lumen-works.example"), "Signature", SIGNATURE);
        let (wide, narrow) = (lay_out(ctx, &m, 900.0), lay_out(ctx, &m, 580.0));
        for start in ["Lumen", "Harbour"] {
            let line = |laid: &Laid| {
                laid.items.iter().find(|i| text_of(i).starts_with(start)).map(|i| i.rect.height()).unwrap_or_else(|| panic!("no {start:?}"))
            };
            assert_eq!(line(&narrow), line(&wide), "{start:?} has as many lines as in a pane wide enough for the table");
        }
        assert!(picture_width(&narrow) < picture_width(&wide), "the logo is the one that gives way");
    });
}

#[test]
fn zoomed_text_still_fits_its_cells() {
    in_frame(false, |ctx| {
        let m = html_message(1, ("Avery Quinn", "avery@lumen-works.example"), "Signature", SIGNATURE);
        let zoomed = {
            let doc = Doc::of(&m);
            let pictures = Pictures::of(ctx);
            let mut pictures = pictures.lock().unwrap();
            let mut laid = Laid::new(1400.0).zoomed(1.25).cut(doc.cuts.clone());
            laid.advance(ctx, &doc.blocks, Some(&m), &mut pictures, usize::MAX);
            laid
        };
        let lines = |laid: &Laid| {
            let line = |start: &str| {
                laid.items.iter().find(|i| text_of(i).starts_with(start)).map(|i| i.rect.height()).unwrap_or_else(|| panic!("no {start:?}"))
            };
            line("Lumen") / line("Harbour")
        };
        assert_eq!(lines(&zoomed), lines(&lay_out(ctx, &m, 1400.0)), "the address wraps no more at 125 % than as it comes");
    });
}
