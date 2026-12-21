//! Line-aware passage splitting with exact byte spans and 1-based line numbers.

use crate::{config::SplitProfile, source::MediaType};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub ordinal: usize,
    pub start_line: usize,
    pub end_line: usize,
    pub start_byte: usize,
    pub end_byte: usize,
}

impl Passage {
    pub fn text<'a>(&self, content: &'a str) -> &'a str {
        &content[self.start_byte..self.end_byte]
    }
}

#[derive(Debug, Clone, Copy)]
struct Segment {
    start: usize,
    end: usize,
    line: usize,
    chars: usize,
    blank: bool,
    heading: bool,
    paragraph_break: bool,
}

/// Splits `content` into passages of at most `profile.size` characters.
///
/// Prefer headings and paragraph boundaries, then line boundaries and whitespace in long
/// lines. Trailing lines up to `profile.overlap` characters are repeated at the start of
/// the next passage, except after a heading break.
pub fn split(content: &str, media: MediaType, profile: SplitProfile) -> Vec<Passage> {
    let segments = segments(content, media, profile.size);
    let gap = |a: usize, b: usize| content[segments[a].end..segments[b].start].chars().count();
    let n = segments.len();
    let mut passages = Vec::new();
    let mut i = 0;

    while i < n {
        while i < n && segments[i].blank {
            i += 1;
        }
        if i == n {
            break;
        }

        let mut j = i;
        let mut len = segments[i].chars;
        let mut heading_break = false;
        let mut paragraph_end = None;
        while j + 1 < n {
            let next = segments[j + 1];
            if media == MediaType::Markdown && next.heading && len >= profile.size / 4 {
                heading_break = true;
                break;
            }
            let added = next.chars + gap(j, j + 1);
            if len + added > profile.size {
                if let Some(end) = paragraph_end {
                    j = end;
                }
                break;
            }
            j += 1;
            len += added;
            if next.paragraph_break && len >= profile.size / 2 {
                paragraph_end = Some(j);
            }
        }

        let mut last = j;
        while last > i && segments[last].blank {
            last -= 1;
        }
        passages.push(Passage {
            ordinal: passages.len(),
            start_line: segments[i].line,
            end_line: segments[last].line,
            start_byte: segments[i].start,
            end_byte: segments[last].end,
        });

        if j + 1 >= n {
            break;
        }
        if heading_break {
            i = j + 1;
            continue;
        }
        let mut k = j + 1;
        let mut carried = 0;
        while k - 1 > i {
            let cost = segments[k - 1].chars + gap(k - 1, k);
            if carried + cost > profile.overlap {
                break;
            }
            k -= 1;
            carried += cost;
        }
        i = k;
    }

    passages
}

fn segments(content: &str, media: MediaType, size: usize) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut offset = 0;
    let mut in_fence = false;

    for (index, raw) in content.split_inclusive('\n').enumerate() {
        let line_no = index + 1;
        let body = raw.strip_suffix('\n').unwrap_or(raw);
        let body = body.strip_suffix('\r').unwrap_or(body);
        let start = offset;
        offset += raw.len();

        let trimmed = body.trim_start();
        let fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        let heading = media == MediaType::Markdown && !in_fence && is_atx_heading(trimmed);
        if media == MediaType::Markdown && fence {
            in_fence = !in_fence;
        }

        let blank = body.trim().is_empty();
        let paragraph_break = blank && (media != MediaType::Markdown || !in_fence);
        let chars = body.chars().count();
        if chars <= size {
            out.push(Segment {
                start,
                end: start + body.len(),
                line: line_no,
                chars,
                blank,
                heading,
                paragraph_break,
            });
            continue;
        }

        let mut piece_start = 0;
        while piece_start < body.len() {
            let remaining = &body[piece_start..];
            let (mut length, mut count) = (0, 0);
            let mut word_boundary = None;
            for (pos, ch) in remaining.char_indices().take(size) {
                length = pos + ch.len_utf8();
                count += 1;
                if ch.is_whitespace() && count >= size / 2 {
                    word_boundary = Some((length, count));
                }
            }
            if length < remaining.len()
                && let Some(boundary) = word_boundary
            {
                (length, count) = boundary;
            }
            out.push(Segment {
                start: start + piece_start,
                end: start + piece_start + length,
                line: line_no,
                chars: count,
                blank,
                heading: heading && piece_start == 0,
                paragraph_break: false,
            });
            piece_start += length;
        }
    }

    out
}

fn is_atx_heading(line: &str) -> bool {
    let hashes = line.chars().take_while(|&c| c == '#').count();
    (1..=6).contains(&hashes)
        && line[hashes..]
            .chars()
            .next()
            .is_none_or(|c| c == ' ' || c == '\t')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(size: usize, overlap: usize) -> SplitProfile {
        SplitProfile { size, overlap }
    }

    #[test]
    fn passage_text_is_the_exact_original_span() {
        let content = "alpha\r\nbeta\r\n\r\ngamma\r\n";
        let passages = split(content, MediaType::Plain, profile(1200, 200));
        assert_eq!(passages.len(), 1);
        let p = &passages[0];
        assert_eq!(p.text(content), "alpha\r\nbeta\r\n\r\ngamma");
        assert_eq!((p.start_line, p.end_line), (1, 4));
    }

    #[test]
    fn line_numbers_follow_the_source() {
        let content = (1..=10)
            .map(|n| format!("line {n:02}"))
            .collect::<Vec<_>>()
            .join("\n");
        let passages = split(&content, MediaType::Plain, profile(23, 0));
        for p in &passages {
            let lines: Vec<&str> = content.lines().collect();
            let expected = lines[p.start_line - 1..p.end_line].join("\n");
            assert_eq!(p.text(&content), expected);
        }
        assert_eq!(passages.first().unwrap().start_line, 1);
        assert_eq!(passages.last().unwrap().end_line, 10);
    }

    #[test]
    fn overlap_repeats_trailing_lines() {
        let content = "aaaa\nbbbb\ncccc\ndddd\neeee";
        let passages = split(content, MediaType::Plain, profile(14, 5));
        assert_eq!(passages[0].text(content), "aaaa\nbbbb\ncccc");
        assert_eq!(passages[1].start_line, 3);
    }

    #[test]
    fn blank_lines_are_trimmed_at_passage_edges() {
        let content = "\n\nfirst\n\n\n";
        let passages = split(content, MediaType::Plain, profile(100, 10));
        assert_eq!(passages.len(), 1);
        assert_eq!(passages[0].text(content), "first");
        assert_eq!(passages[0].start_line, 3);
    }

    #[test]
    fn long_lines_are_cut_at_character_boundaries() {
        let content = "ñ".repeat(25);
        let passages = split(&content, MediaType::Plain, profile(10, 0));
        assert_eq!(passages.len(), 3);
        assert!(
            passages
                .iter()
                .all(|p| p.start_line == 1 && p.end_line == 1)
        );
        let joined: String = passages.iter().map(|p| p.text(&content)).collect();
        assert_eq!(joined, content);
    }

    #[test]
    fn long_lines_prefer_whitespace_without_losing_source_text() {
        let content = "alpha beta gamma";
        let passages = split(content, MediaType::Plain, profile(10, 0));
        assert_eq!(passages[0].text(content), "alpha ");
        assert_eq!(passages[1].text(content), "beta gamma");
        assert_eq!(
            passages.iter().map(|p| p.text(content)).collect::<String>(),
            content
        );
    }

    #[test]
    fn markdown_prefers_a_complete_paragraph_before_an_overflow() {
        let content = "First paragraph here.\n\nSecond paragraph.\nMore words here.";
        let passages = split(content, MediaType::Markdown, profile(45, 0));
        assert_eq!(passages[0].text(content), "First paragraph here.");
        assert_eq!(
            passages[1].text(content),
            "Second paragraph.\nMore words here."
        );
        assert_eq!((passages[1].start_line, passages[1].end_line), (3, 4));
    }

    #[test]
    fn markdown_breaks_before_headings_but_not_inside_fences() {
        let content = "# One\nintro text here\n\n## Two\nmore\n```\n# not a heading\n```\n";
        let passages = split(content, MediaType::Markdown, profile(40, 10));
        assert_eq!(passages[0].text(content), "# One\nintro text here");
        assert!(passages[1].text(content).starts_with("## Two"));
        assert!(
            passages
                .iter()
                .all(|p| !p.text(content).starts_with("# not"))
        );
    }

    #[test]
    fn every_passage_respects_the_size() {
        let content = "word ".repeat(2000);
        let passages = split(&content, MediaType::Plain, profile(120, 30));
        assert!(
            passages
                .iter()
                .all(|p| p.text(&content).chars().count() <= 120)
        );
    }
}
