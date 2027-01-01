//! Text handling. Stored originals are never changed; these make copies.

use unicode_normalization::UnicodeNormalization;

/// A form for searching: compatibility-normalised (so full- and half-width
/// forms match), lower case, and katakana folded to hiragana. The frontend
/// applies the same rules to what is typed (`src/utils/search.ts`).
pub fn normalize(text: &str) -> String {
    text.nfkc()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            '\u{30a1}'..='\u{30f6}' => char::from_u32(u32::from(c) - 0x60).unwrap_or(c),
            _ => c,
        })
        .collect()
}

/// Many older Japanese files hold Shift-JIS bytes in tags that claim to be
/// Latin-1, which turns "テスト" into "ƒeƒXƒg". Reverses that when the result
/// is convincingly Japanese; otherwise returns the text unchanged.
pub fn repair_shift_jis(text: &str) -> String {
    let unchanged = || text.to_string();
    let Ok(bytes) = text
        .chars()
        .map(|c| u8::try_from(u32::from(c)))
        .collect::<Result<Vec<u8>, _>>()
    else {
        return unchanged();
    };
    let high = bytes.iter().filter(|&&b| b >= 0x80).count();
    // Accented European text has only the odd byte above ASCII.
    if high < 2 || high * 5 < bytes.len() * 2 {
        return unchanged();
    }
    let Some(decoded) =
        encoding_rs::SHIFT_JIS.decode_without_bom_handling_and_without_replacement(&bytes)
    else {
        return unchanged();
    };
    let japanese = decoded.chars().filter(|&c| is_japanese(c)).count();
    let private = decoded
        .chars()
        .any(|c| ('\u{e000}'..='\u{f8ff}').contains(&c));
    if japanese >= 2 && !private {
        decoded.into_owned()
    } else {
        unchanged()
    }
}

/// Kana or a common ideograph (half-width kana are excluded on purpose: single
/// Latin-1 symbols decode to them).
fn is_japanese(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}')
}
