// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 anarqz and contributors. Part of DeluxeKartMP: https://github.com/InfinityMP/DeluxeKartMP
// Free software under the GNU AGPL v3 or later (LICENSE). Built on NobodyPlaysLonelyNow by anarqz,
// https://github.com/InfinityMP/NobodyPlaysLonelyNow (its additional terms: npln/ADDITIONAL-TERMS.md).
//! On Infinity a player is shown by the gamertag its seat ticket names, never by a name typed into its game.
//!
//! What MK8 (4.0.1) uploads as its player's common data (Ranking 112/4), and shows on friend cards (112/22), starts:
//! country (u32), the player's Mii (nn::mii::CharInfo, 0x58 bytes, then its source u32), the account's nickname (0x21
//! bytes of UTF-8 and its end) and padding: 0x84 bytes. The Mii's own name is 10 UTF-16 characters and their end at
//! CharInfo+0x10. MK8-online on Infinity names both after the gamertag (the account's in full, the Mii's cut to 10).

/// Where the fields are in the common data.
const MII: usize = 4;
const MII_NAME: usize = MII + 0x10;
const MII_NAME_CHARS: usize = 10;
const NICKNAME: usize = MII + 0x5c;
const NICKNAME_SIZE: usize = 0x21;
const CARD: usize = 0x84;

/// A plain Mii (the server's stand-in "Guest", nn::mii::CharInfoRaw::Verify accepts it) for a card that can't be read.
const STAND_IN_MII: [u8; 0x5c] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x47, 0x00, 0x75,
    0x00, 0x65, 0x00, 0x73, 0x00, 0x74, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x40, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x21, 0x01, 0x00, 0x02, 0x00, 0x04, 0x03, 0x04,
    0x02, 0x0c, 0x06, 0x01, 0x04, 0x03, 0x06, 0x02, 0x0a, 0x01, 0x04, 0x09, 0x17, 0x00, 0x04, 0x03, 0x0d, 0x00, 0x00,
    0x00, 0x04, 0x0a, 0x00, 0x00, 0x04, 0x0a, 0x00, 0x04, 0x02, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00,
];

use npln_server::Named;

/// What `data`, uploaded by the player whose ticket names `gamertag`, says of its name: [`Named::Gamertag`] when it
/// names the player by `gamertag`, both as the account and as the Mii; otherwise [`Named::Other`], with what it says
/// (`claimed`, for the log) and the same card with the gamertag (`fixed`, what others are shown).
pub fn check(gamertag: &str, data: &[u8]) -> Named {
    if data.len() < CARD {
        let mut fixed = vec![0; CARD];
        fixed[MII..NICKNAME].copy_from_slice(&STAND_IN_MII);
        name(&mut fixed, gamertag);
        return Named::Other { claimed: "(unreadable)".into(), fixed };
    }
    let mut fixed = data.to_vec();
    name(&mut fixed, gamertag);
    if fixed == data {
        return Named::Gamertag(fixed);
    }
    let claimed = format!("account {:?}, Mii {:?}", nickname(data), mii_name(data));
    Named::Other { claimed, fixed }
}

/// [`check`] for whoever is not to be kicked for it: the card names the player by `gamertag` whatever it said, and the
/// name it said is in the log.
pub fn gamertag(gamertag: &str, data: &[u8]) -> Named {
    Named::Gamertag(match check(gamertag, data) {
        Named::Gamertag(card) => card,
        Named::Other { claimed, fixed } => {
            eprintln!("another name than the gamertag, shown by the gamertag: {gamertag} said {claimed}");
            fixed
        }
    })
}

/// Names the card after `gamertag`: the account's nickname in full, the Mii cut to its 10 characters.
fn name(card: &mut [u8], gamertag: &str) {
    let nickname = &mut card[NICKNAME..NICKNAME + NICKNAME_SIZE];
    nickname.fill(0);
    let bytes = &gamertag.as_bytes()[..gamertag.len().min(NICKNAME_SIZE - 1)];
    nickname[..bytes.len()].copy_from_slice(bytes);
    let mii = &mut card[MII_NAME..MII_NAME + 2 * (MII_NAME_CHARS + 1)];
    mii.fill(0);
    for (slot, unit) in mii.chunks_exact_mut(2).zip(gamertag.encode_utf16().take(MII_NAME_CHARS)) {
        slot.copy_from_slice(&unit.to_le_bytes());
    }
}

fn nickname(card: &[u8]) -> String {
    let field = &card[NICKNAME..NICKNAME + NICKNAME_SIZE];
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    String::from_utf8_lossy(&field[..end]).into_owned()
}

fn mii_name(card: &[u8]) -> String {
    let units: Vec<u16> = card[MII_NAME..MII_NAME + 2 * (MII_NAME_CHARS + 1)]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|u| *u != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card as MK8 uploads it: country, Mii named `mii`, account `account`, and 4 bytes after the card.
    fn card(mii: &str, account: &str) -> Vec<u8> {
        let mut data = vec![0xee; CARD + 4];
        data[..4].copy_from_slice(&[0, 0, 0, 0x31]);
        data[MII..NICKNAME].copy_from_slice(&STAND_IN_MII);
        data[MII_NAME..MII_NAME + 22].fill(0);
        for (i, unit) in mii.encode_utf16().enumerate() {
            data[MII_NAME + 2 * i..MII_NAME + 2 * i + 2].copy_from_slice(&unit.to_le_bytes());
        }
        data[NICKNAME..NICKNAME + NICKNAME_SIZE].fill(0);
        data[NICKNAME..NICKNAME + account.len()].copy_from_slice(account.as_bytes());
        data
    }

    #[test]
    fn a_card_named_after_the_gamertag_is_kept() {
        let data = card("Halochist8", "Halochist8742");
        assert_eq!(check("Halochist8742", &data), Named::Gamertag(data.clone()));
        let short = card("Ana", "Ana");
        assert_eq!(check("Ana", &short), Named::Gamertag(short.clone()));
    }

    #[test]
    fn another_name_is_claimed_and_fixed() {
        // What MK8-online sent before: the Mii's name as the account's.
        let data = card("Slur", "Slur");
        let Named::Other { claimed, fixed } = check("Halochist8742", &data) else { panic!("kept") };
        assert_eq!(claimed, r#"account "Slur", Mii "Slur""#);
        assert_eq!(fixed, card("Halochist8", "Halochist8742"));
        assert_eq!(check("Halochist8742", &fixed), Named::Gamertag(fixed.clone()));
        // Everything but the names stays: country, the Mii's looks, what comes after.
        assert_eq!(fixed[..MII_NAME], data[..MII_NAME]);
        assert_eq!(fixed[MII_NAME + 22..NICKNAME], data[MII_NAME + 22..NICKNAME]);
        assert_eq!(fixed[NICKNAME + NICKNAME_SIZE..], data[NICKNAME + NICKNAME_SIZE..]);
        // Only one of the two names, or another case, is still another name.
        for (mii, account) in [("Halochist8", "Slur"), ("Slur", "Halochist8742"), ("halochist8", "halochist8742")] {
            assert!(matches!(check("Halochist8742", &card(mii, account)), Named::Other { .. }), "{mii} {account}");
        }
        // A name past its end, or bytes left after the end, is another name too.
        let mut tail = card("Halochist8", "Halochist8742");
        tail[NICKNAME + 20] = b'x';
        assert!(matches!(check("Halochist8742", &tail), Named::Other { .. }));
    }

    /// What today's MK8-online sends: nobody is put out for it, and others still read the gamertag alone.
    #[test]
    fn a_mii_with_another_name_plays_on_under_the_gamertag() {
        for data in [card("Slur", "Slur"), card("Halochist8", "Halochist8742"), vec![1, 2, 3]] {
            let Named::Gamertag(shown) = gamertag("Halochist8742", &data) else { panic!("kicked") };
            assert_eq!((nickname(&shown), mii_name(&shown)), ("Halochist8742".into(), "Halochist8".into()));
        }
    }

    #[test]
    fn a_card_that_cant_be_read_becomes_a_plain_one() {
        let Named::Other { claimed, fixed } = check("Ana", &[1, 2, 3]) else { panic!("kept") };
        assert_eq!(claimed, "(unreadable)");
        assert_eq!(fixed.len(), CARD);
        assert_eq!((nickname(&fixed), mii_name(&fixed)), ("Ana".into(), "Ana".into()));
        assert_eq!(check("Ana", &fixed), Named::Gamertag(fixed.clone()));
    }

    #[test]
    fn claimed_names_are_printable_in_the_log() {
        let mut data = card("Ana", "Ana");
        data[NICKNAME..NICKNAME + 3].copy_from_slice(b"\n\xff\"");
        let Named::Other { claimed, .. } = check("Ana", &data) else { panic!("kept") };
        assert!(!claimed.contains('\n') && claimed.starts_with("account \"\\n"), "{claimed}");
    }
}
