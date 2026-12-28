/// Pure-Rust Persian/Arabic reshaper with ZWNJ (نیم‌فاصله) support,
/// BiDi visual ordering, and Markdown fenced-code block segmentation.

#[derive(Debug, Clone)]
pub enum MessageSegment {
    Prose { text: String, is_rtl: bool },
    Code { lang: String, code: String },
}

pub fn split_message_segments(raw: &str) -> Vec<MessageSegment> {
    let mut out = Vec::new();
    let mut in_code = false;
    let mut code_lang = String::new();
    let mut buf = String::new();

    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(after_fence) = trimmed.strip_prefix("```") {
            if !in_code {
                flush_prose(&mut out, &mut buf);
                in_code = true;
                code_lang = after_fence.trim().to_string();
            } else {
                let code_txt = std::mem::take(&mut buf);
                out.push(MessageSegment::Code {
                    lang: if code_lang.is_empty() {
                        "code".to_string()
                    } else {
                        std::mem::take(&mut code_lang)
                    },
                    code: code_txt.trim_end_matches('\n').to_string(),
                });
                in_code = false;
            }
            continue;
        }
        if !buf.is_empty() {
            buf.push('\n');
        }
        buf.push_str(line);
    }

    if in_code {
        out.push(MessageSegment::Code {
            lang: if code_lang.is_empty() {
                "code".to_string()
            } else {
                code_lang
            },
            code: buf,
        });
    } else {
        flush_prose(&mut out, &mut buf);
    }
    out
}

fn flush_prose(out: &mut Vec<MessageSegment>, buf: &mut String) {
    let txt = std::mem::take(buf);
    let trimmed = txt.trim();
    if trimmed.is_empty() {
        return;
    }
    // Split into paragraphs so Persian paragraphs align right and English paragraphs align left
    for para in trimmed.split("\n\n") {
        let p = para.trim();
        if p.is_empty() {
            continue;
        }
        let rtl = is_primarily_rtl(p);
        out.push(MessageSegment::Prose {
            text: p.to_string(),
            is_rtl: rtl,
        });
    }
}

fn is_rtl_char(c: char) -> bool {
    matches!(
        c as u32,
        0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF
    )
}

pub fn has_rtl(s: &str) -> bool {
    s.chars().any(is_rtl_char)
}

pub fn is_primarily_rtl(s: &str) -> bool {
    let mut rtl = 0usize;
    let mut ltr = 0usize;
    for c in s.chars() {
        if is_rtl_char(c) {
            rtl += 1;
        } else if c.is_ascii_alphabetic() {
            ltr += 1;
        }
    }
    rtl > 0 && rtl * 2 >= ltr
}

// Tuple: (isolated, final, initial, medial) — '\0' means does not connect to next letter
fn forms(c: char) -> Option<(char, char, char, char)> {
    let t = match c {
        '\u{0622}' => ('\u{FE81}', '\u{FE82}', '\0', '\0'), // آ
        '\u{0623}' => ('\u{FE83}', '\u{FE84}', '\0', '\0'), // أ
        '\u{0624}' => ('\u{FE85}', '\u{FE86}', '\0', '\0'), // ؤ
        '\u{0625}' => ('\u{FE87}', '\u{FE88}', '\0', '\0'), // إ
        '\u{0626}' => ('\u{FE89}', '\u{FE8A}', '\u{FE8B}', '\u{FE8C}'), // ئ
        '\u{0627}' => ('\u{FE8D}', '\u{FE8E}', '\0', '\0'), // ا
        '\u{0628}' => ('\u{FE8F}', '\u{FE90}', '\u{FE91}', '\u{FE92}'), // ب
        '\u{067E}' => ('\u{FB56}', '\u{FB57}', '\u{FB58}', '\u{FB59}'), // پ
        '\u{0629}' => ('\u{FE93}', '\u{FE94}', '\0', '\0'), // ة
        '\u{062A}' => ('\u{FE95}', '\u{FE96}', '\u{FE97}', '\u{FE98}'), // ت
        '\u{062B}' => ('\u{FE99}', '\u{FE9A}', '\u{FE9B}', '\u{FE9C}'), // ث
        '\u{062C}' => ('\u{FE9D}', '\u{FE9E}', '\u{FE9F}', '\u{FEA0}'), // ج
        '\u{0686}' => ('\u{FB7A}', '\u{FB7B}', '\u{FB7C}', '\u{FB7D}'), // چ
        '\u{062D}' => ('\u{FEA1}', '\u{FEA2}', '\u{FEA3}', '\u{FEA4}'), // ح
        '\u{062E}' => ('\u{FEA5}', '\u{FEA6}', '\u{FEA7}', '\u{FEA8}'), // خ
        '\u{062F}' => ('\u{FEA9}', '\u{FEAA}', '\0', '\0'), // د
        '\u{0630}' => ('\u{FEAB}', '\u{FEAC}', '\0', '\0'), // ذ
        '\u{0631}' => ('\u{FEAD}', '\u{FEAE}', '\0', '\0'), // ر
        '\u{0632}' => ('\u{FEAF}', '\u{FEB0}', '\0', '\0'), // ز
        '\u{0698}' => ('\u{FB8A}', '\u{FB8B}', '\0', '\0'), // ژ
        '\u{0633}' => ('\u{FEB1}', '\u{FEB2}', '\u{FEB3}', '\u{FEB4}'), // س
        '\u{0634}' => ('\u{FEB5}', '\u{FEB6}', '\u{FEB7}', '\u{FEB8}'), // ش
        '\u{0635}' => ('\u{FEB9}', '\u{FEBA}', '\u{FEBB}', '\u{FEBC}'), // ص
        '\u{0636}' => ('\u{FEBD}', '\u{FEBE}', '\u{FEBF}', '\u{FEC0}'), // ض
        '\u{0637}' => ('\u{FEC1}', '\u{FEC2}', '\u{FEC3}', '\u{FEC4}'), // ط
        '\u{0638}' => ('\u{FEC5}', '\u{FEC6}', '\u{FEC7}', '\u{FEC8}'), // ظ
        '\u{0639}' => ('\u{FEC9}', '\u{FECA}', '\u{FECB}', '\u{FECC}'), // ع
        '\u{063A}' => ('\u{FECD}', '\u{FECE}', '\u{FECF}', '\u{FED0}'), // غ
        '\u{0641}' => ('\u{FED1}', '\u{FED2}', '\u{FED3}', '\u{FED4}'), // ف
        '\u{0642}' => ('\u{FED5}', '\u{FED6}', '\u{FED7}', '\u{FED8}'), // ق
        '\u{0643}' | '\u{06A9}' => ('\u{FED9}', '\u{FEDA}', '\u{FEDB}', '\u{FEDC}'), // ک
        '\u{06AF}' => ('\u{FB92}', '\u{FB93}', '\u{FB94}', '\u{FB95}'), // گ
        '\u{0644}' => ('\u{FEDD}', '\u{FEDE}', '\u{FEDF}', '\u{FEE0}'), // ل
        '\u{0645}' => ('\u{FEE1}', '\u{FEE2}', '\u{FEE3}', '\u{FEE4}'), // م
        '\u{0646}' => ('\u{FEE5}', '\u{FEE6}', '\u{FEE7}', '\u{FEE8}'), // ن
        '\u{0647}' => ('\u{FEE9}', '\u{FEEA}', '\u{FEEB}', '\u{FEEC}'), // ه
        '\u{0648}' => ('\u{FEED}', '\u{FEEE}', '\0', '\0'), // و
        '\u{0649}' | '\u{064A}' | '\u{06CC}' => ('\u{FEF1}', '\u{FEF2}', '\u{FEF3}', '\u{FEF4}'), // ی
        _ => return None,
    };
    Some(t)
}

fn connects_left(c: char) -> bool {
    forms(c).map(|f| f.2 != '\0').unwrap_or(false)
}

fn reshape_word_rtl(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let n = chars.len();
    let mut shaped = Vec::with_capacity(n);
    let mut i = 0;

    while i < n {
        let cur = chars[i];
        // ZWNJ (نیم‌فاصله): break connection cleanly without emitting an unknown glyph box
        if cur == '\u{200C}' || cur == '\u{200D}' || cur == '\u{200F}' || cur == '\u{200E}' {
            i += 1;
            continue;
        }
        // Lam-Alef ligatures (لا، لآ، لأ، لإ)
        if cur == '\u{0644}'
            && i + 1 < n
            && matches!(chars[i + 1], '\u{0627}' | '\u{0622}' | '\u{0623}' | '\u{0625}')
        {
            let prev_conn = i > 0 && connects_left(chars[i - 1]);
            let lig = match (chars[i + 1], prev_conn) {
                ('\u{0622}', false) => '\u{FEF5}',
                ('\u{0622}', true) => '\u{FEF6}',
                ('\u{0623}', false) => '\u{FEF7}',
                ('\u{0623}', true) => '\u{FEF8}',
                ('\u{0625}', false) => '\u{FEF9}',
                ('\u{0625}', true) => '\u{FEFA}',
                (_, false) => '\u{FEFB}',
                (_, true) => '\u{FEFC}',
            };
            shaped.push(lig);
            i += 2;
            continue;
        }

        if let Some((iso, fin, ini, med)) = forms(cur) {
            let prev_conn = i > 0 && connects_left(chars[i - 1]);
            let next_conn = i + 1 < n && forms(chars[i + 1]).is_some() && ini != '\0';
            let ch = match (prev_conn, next_conn) {
                (true, true) if med != '\0' => med,
                (true, false) => fin,
                (false, true) if ini != '\0' => ini,
                _ => iso,
            };
            shaped.push(ch);
        } else {
            // Mirror paired brackets in RTL visual order
            let mirrored = match cur {
                '(' => ')',
                ')' => '(',
                '[' => ']',
                ']' => '[',
                '«' => '»',
                '»' => '«',
                other => other,
            };
            shaped.push(mirrored);
        }
        i += 1;
    }

    shaped.into_iter().rev().collect()
}

pub fn format_display_text(text: &str) -> String {
    if !has_rtl(text) {
        return text.to_string();
    }
    text.lines()
        .map(format_display_line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_display_line(line: &str) -> String {
    if !has_rtl(line) {
        return line.to_string();
    }
    let mut runs: Vec<(bool, String)> = Vec::new();
    let mut cur = String::new();
    let mut cur_rtl = true;

    for token in line.split_inclusive(' ') {
        let token_rtl = has_rtl(token);
        let has_latin = token.chars().any(|c| c.is_ascii_alphanumeric());
        let rtl = if !has_latin && !token_rtl {
            cur_rtl
        } else {
            token_rtl
        };

        if runs.is_empty() && cur.is_empty() {
            cur_rtl = rtl;
        }
        if rtl == cur_rtl {
            cur.push_str(token);
        } else {
            runs.push((cur_rtl, std::mem::take(&mut cur)));
            cur_rtl = rtl;
            cur.push_str(token);
        }
    }
    if !cur.is_empty() {
        runs.push((cur_rtl, cur));
    }

    let mut out_parts: Vec<String> = Vec::with_capacity(runs.len());
    for (is_rtl, run) in runs.into_iter().rev() {
        if is_rtl {
            let words: Vec<String> = run
                .split(' ')
                .rev()
                .map(|w| {
                    if has_rtl(w) {
                        reshape_word_rtl(w)
                    } else {
                        w.to_string()
                    }
                })
                .collect();
            out_parts.push(words.join(" "));
        } else {
            out_parts.push(run.trim().to_string());
        }
    }
    out_parts.join(" ")
}
