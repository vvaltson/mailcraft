// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Mail the owner sent, in the Sent Items of the account whose address it is from, is taken at its
//! word for the senders and domains whose pictures are always downloaded: no server vouches for it,
//! as it never came in. Addresses are invented.

use mailcraft_model::FolderKind;

use super::super::remote::{Access, access};
use super::{Host, app_with, png, web_message};

#[test]
fn own_sent_mail_needs_no_servers_word() {
    let pictures = vec!["https://a.lumen-works.example/logo.png".to_string()];
    let unvouched = |n, from: &str, subject: &str| {
        let mut m = web_message(n, from, subject, &pictures);
        m.headers.clear();
        m
    };
    let (mut app, ids) = app_with(vec![
        unvouched(0, "avery@lumen-works.example", "Mine, sent"),
        unvouched(1, "someone@lumen-works.example", "Not mine, in Sent Items"),
        unvouched(2, "avery@lumen-works.example", "Says it is mine, in the Inbox"),
    ]);
    let account = app.session.mailbox.messages.get(&ids[0]).unwrap().account;
    let sent = app.session.mailbox.folder_of_kind(account, FolderKind::Sent).unwrap();
    app.session.mailbox.move_messages(&[ids[0], ids[1]], sent).unwrap();
    app.ui.picture_domains = vec!["lumen-works.example".to_string()];
    let _host = Host::answering(&mut app, |_| Ok(png(40, 30)));
    let access_of = |id| access(&app, app.session.mailbox.messages.get(&id).unwrap());
    assert_eq!(access_of(ids[0]), Access::Allowed, "the owner's own sent mail");
    assert_eq!(access_of(ids[1]), Access::Blocked, "someone else's address, even in Sent Items");
    assert_eq!(access_of(ids[2]), Access::Blocked, "the owner's address on mail that came in");
    // Without the domain remembered, the owner's own sent mail is asked for as before.
    app.ui.picture_domains.clear();
    assert_eq!(access(&app, app.session.mailbox.messages.get(&ids[0]).unwrap()), Access::Blocked);
}
