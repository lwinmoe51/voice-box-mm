use once_cell::sync::Lazy;
use regex::Regex;

const DIGITS: [&str; 10] = [
    "သုည",
    "တစ်",
    "နှစ်",
    "သုံး",
    "လေး",
    "ငါး",
    "ခြောက်",
    "ခုနစ်",
    "ရှစ်",
    "ကိုး",
];

static NUMBER_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"(?P<int>(?:[0-9၀-၉]{1,3}(?:,[0-9၀-၉]{3})+|[0-9၀-၉]+))(?:\.(?P<frac>[0-9၀-၉]+))?(?P<k>[kK])?(?P<pct>\s?%)?(?P<cur>\s?(?:Ks|KS|ks|MMK|mmk|Kyats?|kyats?))?",
    )
    .expect("valid number matcher")
});

fn digit_value(c: char) -> Option<u32> {
    match c {
        '0'..='9' => Some(c as u32 - '0' as u32),
        '၀'..='၉' => Some(c as u32 - '၀' as u32),
        _ => None,
    }
}

fn is_myanmar_digit(c: char) -> bool {
    ('၀'..='၉').contains(&c)
}

fn ascii_digits(value: &str) -> String {
    value
        .chars()
        .map(|c| match digit_value(c) {
            Some(d) => char::from_digit(d, 10).unwrap_or(c),
            None => c,
        })
        .collect()
}

fn below_lakh(n: u64) -> String {
    let places = ["", "ဆယ်", "ရာ", "ထောင်", "သောင်း"];
    let creaky = [("ဆယ်", "ဆယ့်"), ("ရာ", "ရာ့"), ("ထောင်", "ထောင့်")];
    let digits = n.to_string();
    let nonzero: Vec<(usize, u32)> = digits
        .chars()
        .enumerate()
        .filter_map(|(index, c)| {
            let d = c.to_digit(10).unwrap_or(0);
            (d != 0).then_some((digits.len() - index - 1, d))
        })
        .collect();

    let mut out = String::new();
    for (index, (place, digit)) in nonzero.iter().copied().enumerate() {
        if place == 0 {
            out.push_str(DIGITS[digit as usize]);
            continue;
        }
        let mut unit = places[place];
        if index + 1 < nonzero.len() {
            if let Some((_, changed)) = creaky.iter().copied().find(|(plain, _)| *plain == unit) {
                unit = changed;
            }
        }
        if !(digit == 1 && place == 1 && index == 0) {
            out.push_str(DIGITS[digit as usize]);
        }
        out.push_str(unit);
    }
    out
}

fn number_words(n: u64) -> String {
    if n == 0 {
        return DIGITS[0].to_owned();
    }
    let mut remainder = n;
    let mut lakh_groups = Vec::new();
    while remainder >= 100_000 {
        lakh_groups.push(remainder % 100_000);
        remainder /= 100_000;
    }
    let mut out = below_lakh(remainder);
    for group in lakh_groups.into_iter().rev() {
        out.push_str("သိန်း");
        if group > 0 {
            out.push_str(&below_lakh(group));
        }
    }
    out
}

fn digit_by_digit(value: &str) -> String {
    let mut out = String::with_capacity(value.len().saturating_mul(4));
    for digit in value.chars().filter_map(digit_value) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(DIGITS[digit as usize]);
    }
    out
}

fn is_ascii_alpha(c: char) -> bool {
    c.is_ascii_alphabetic()
}

fn is_word_char(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

fn convert_number(captures: &regex::Captures<'_>, text: &str, whole_end: usize) -> (String, usize) {
    let raw_int = captures.name("int").map(|m| m.as_str()).unwrap_or("");
    let raw = ascii_digits(&raw_int.replace(',', ""));
    let frac = captures.name("frac").map(|m| m.as_str());
    let k = captures.name("k");
    let pct = captures.name("pct");
    let cur = captures.name("cur");

    let mut end = whole_end;
    let k_valid = k.map_or(true, |m| {
        !text[m.end()..].chars().next().is_some_and(is_ascii_alpha)
    });
    let has_k = k.is_some() && k_valid;
    if k.is_some() && !k_valid {
        end = k.map(|m| m.start()).unwrap_or(end).min(end);
    }
    let cur_ok = k_valid
        && cur.is_some_and(|m| {
            let after = &text[m.start() + m.as_str().len()..];
            !after.chars().next().is_some_and(is_word_char)
        });
    if cur.is_some() && !cur_ok {
        end = cur.map(|m| m.start()).unwrap_or(end).min(end);
    }
    if !k_valid && pct.is_some() {
        end = pct.map(|m| m.start()).unwrap_or(end).min(end);
    }
    if !k_valid && cur.is_some() {
        end = k.map(|m| m.start()).unwrap_or(end).min(end);
    }

    let leading_zero = raw.len() > 1 && raw.starts_with('0') && frac.is_none();
    let mut spoken = if leading_zero || raw.len() > 10 {
        digit_by_digit(&raw)
    } else {
        let number = raw.parse::<u64>().unwrap_or(0) * if has_k { 1_000 } else { 1 };
        number_words(number)
    };
    if !leading_zero && raw.len() <= 10 {
        if let Some(fraction) = frac {
            spoken.push_str(" ဒသမ ");
            spoken.push_str(&digit_by_digit(&ascii_digits(fraction)));
        }
    }
    if pct.is_some() && k_valid && end >= pct.unwrap().end() {
        spoken.push_str(" ရာခိုင်နှုန်း");
    }
    if cur_ok && end >= cur.unwrap().end() {
        spoken.push_str(" ကျပ်");
    }
    (format!(" {spoken} "), end)
}

fn verbalize_wa_runs(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(current) = chars.next() {
        let is_digit = is_myanmar_digit(current);
        let wa_ok = current == 'ဝ' && chars.peek().is_none_or(|next| !('ါ'..='ှ').contains(next));
        if !is_digit && !wa_ok {
            out.push(current);
            continue;
        }
        let mut run = String::new();
        run.push(current);
        let mut contains_myanmar_digit = false;
        contains_myanmar_digit |= is_digit;
        loop {
            let Some(&next) = chars.peek() else { break };
            let digit = is_myanmar_digit(next);
            let wa = next == 'ဝ'
                && chars
                    .clone()
                    .nth(1)
                    .is_none_or(|following| !('ါ'..='ှ').contains(&following));
            if digit || wa {
                let next = chars.next().expect("peeked character exists");
                run.push(next);
                if digit {
                    contains_myanmar_digit = true;
                }
            } else {
                break;
            }
        }
        for ch in run.chars() {
            out.push(if ch == 'ဝ' && contains_myanmar_digit {
                '၀'
            } else {
                ch
            });
        }
    }
    out
}

/// Convert numeric text to Burmese words, matching the Nara Mini Python frontend.
pub fn verbalize(text: &str) -> String {
    if !text.chars().any(|c| digit_value(c).is_some()) {
        return text.to_owned();
    }
    let normalized = verbalize_wa_runs(text);
    let mut out = String::with_capacity(normalized.len());
    let mut last = 0;
    for found in NUMBER_RE.captures_iter(&normalized) {
        let Some(all) = found.get(0) else { continue };
        if found.name("int").is_none() || all.start() < last {
            continue;
        }
        out.push_str(&normalized[last..all.start()]);
        let (replacement, end) = convert_number(&found, &normalized, all.end());
        if end <= all.start() {
            out.push_str(all.as_str());
            last = all.end();
        } else {
            out.push_str(&replacement);
            last = end;
        }
    }
    out.push_str(&normalized[last..]);

    let mut compact = String::with_capacity(out.len());
    let mut chars = out.chars().peekable();
    while let Some(ch) = chars.next() {
        if matches!(ch, ' ' | '\t') {
            let mut count = 1;
            while chars.peek().is_some_and(|next| matches!(next, ' ' | '\t')) {
                chars.next();
                count += 1;
            }
            compact.push(if count >= 2 { ' ' } else { ch });
        } else {
            compact.push(ch);
        }
    }
    let compact = compact.trim_end_matches(' ');
    let mut cleaned = String::with_capacity(compact.len());
    let mut chars = compact.chars().peekable();
    while let Some(c) = chars.next() {
        if c == ' ' && chars.peek().is_some_and(|next| "!?.,။၊".contains(*next)) {
            continue;
        }
        cleaned.push(c);
    }
    cleaned.trim().to_owned()
}
