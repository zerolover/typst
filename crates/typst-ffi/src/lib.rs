use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::slice;

use typst_syntax::{LinkedNode, Tag, highlight, parse};

/// Status returned by the highlighter.
#[repr(C)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum TypstSyntaxHighlightStatus {
    Ok = 0,
    NullArgument = 1,
    InvalidUtf16 = 2,
    Panic = 3,
}

/// Stable C representation of `typst_syntax::Tag`.
#[repr(C)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum TypstSyntaxHighlightTag {
    Comment = 0,
    Punctuation = 1,
    Escape = 2,
    Strong = 3,
    Emph = 4,
    Link = 5,
    Raw = 6,
    Label = 7,
    Ref = 8,
    Heading = 9,
    ListMarker = 10,
    ListTerm = 11,
    MathDelimiter = 12,
    MathOperator = 13,
    MathGroupingParens = 14,
    Keyword = 15,
    Operator = 16,
    Number = 17,
    String = 18,
    Function = 19,
    Interpolated = 20,
    Error = 21,
}

/// One raw Typst highlight span.
///
/// Ranges are UTF-16 code-unit offsets into the input source, end exclusive.
/// Spans can overlap because they preserve Typst's original syntax-tree
/// highlighting model.
#[repr(C)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct TypstSyntaxHighlightSpan {
    pub start: u64,
    pub end: u64,
    pub tag: u32,
}

/// Owned highlighter output.
///
/// The caller must release this with `typst_syntax_highlight_result_free`.
#[repr(C)]
#[derive(Debug)]
pub struct TypstSyntaxHighlightResult {
    pub spans: *mut TypstSyntaxHighlightSpan,
    pub len: usize,
}

/// Highlight Typst source and return raw, potentially overlapping spans.
///
/// `source` must point to UTF-16 data of length `source_len`.
/// `out` must be a valid pointer. On success, `out` owns the returned span
/// buffer and must be passed to `typst_syntax_highlight_result_free`.
#[unsafe(no_mangle)]
pub extern "C" fn typst_syntax_highlight(
    source: *const u16,
    source_len: usize,
    out: *mut TypstSyntaxHighlightResult,
) -> TypstSyntaxHighlightStatus {
    if out.is_null() || (source.is_null() && source_len != 0) {
        return TypstSyntaxHighlightStatus::NullArgument;
    }

    // Always initialize output so cleanup is safe after non-OK statuses.
    unsafe {
        *out = TypstSyntaxHighlightResult { spans: ptr::null_mut(), len: 0 };
    }

    let result = catch_unwind(AssertUnwindSafe(|| {
        let units = if source_len == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(source, source_len) }
        };
        let text = String::from_utf16(units)
            .map_err(|_| TypstSyntaxHighlightStatus::InvalidUtf16)?;

        let root = parse(&text);
        let utf16_offsets = byte_to_utf16_offsets(&text);
        let mut spans = Vec::new();
        collect_highlights(&mut spans, &LinkedNode::new(&root), &utf16_offsets);

        let len = spans.len();
        let spans = spans.into_boxed_slice();
        let spans = Box::into_raw(spans) as *mut TypstSyntaxHighlightSpan;

        unsafe {
            *out = TypstSyntaxHighlightResult { spans, len };
        }

        Ok(TypstSyntaxHighlightStatus::Ok)
    }));

    match result {
        Ok(Ok(status)) => status,
        Ok(Err(status)) => status,
        Err(_) => TypstSyntaxHighlightStatus::Panic,
    }
}

/// Free a result allocated by `typst_syntax_highlight`.
#[unsafe(no_mangle)]
pub extern "C" fn typst_syntax_highlight_result_free(
    result: *mut TypstSyntaxHighlightResult,
) {
    if result.is_null() {
        return;
    }

    let result = unsafe { &mut *result };
    if !result.spans.is_null() {
        let slice = ptr::slice_from_raw_parts_mut(result.spans, result.len);
        unsafe {
            drop(Box::from_raw(slice));
        }
    }

    result.spans = ptr::null_mut();
    result.len = 0;
}

fn collect_highlights(
    spans: &mut Vec<TypstSyntaxHighlightSpan>,
    node: &LinkedNode,
    utf16_offsets: &[u64],
) {
    if let Some(tag) = highlight(node) {
        let range = node.range();
        spans.push(TypstSyntaxHighlightSpan {
            start: utf16_offsets[range.start],
            end: utf16_offsets[range.end],
            tag: ffi_tag(tag) as u32,
        });
    }

    for child in node.children() {
        collect_highlights(spans, &child, utf16_offsets);
    }
}

fn byte_to_utf16_offsets(text: &str) -> Vec<u64> {
    let mut offsets = vec![0; text.len() + 1];
    let mut utf16_offset = 0u64;

    for (byte_offset, ch) in text.char_indices() {
        offsets[byte_offset] = utf16_offset;
        utf16_offset += ch.len_utf16() as u64;
        offsets[byte_offset + ch.len_utf8()] = utf16_offset;
    }

    offsets
}

fn ffi_tag(tag: Tag) -> TypstSyntaxHighlightTag {
    match tag {
        Tag::Comment => TypstSyntaxHighlightTag::Comment,
        Tag::Punctuation => TypstSyntaxHighlightTag::Punctuation,
        Tag::Escape => TypstSyntaxHighlightTag::Escape,
        Tag::Strong => TypstSyntaxHighlightTag::Strong,
        Tag::Emph => TypstSyntaxHighlightTag::Emph,
        Tag::Link => TypstSyntaxHighlightTag::Link,
        Tag::Raw => TypstSyntaxHighlightTag::Raw,
        Tag::Label => TypstSyntaxHighlightTag::Label,
        Tag::Ref => TypstSyntaxHighlightTag::Ref,
        Tag::Heading => TypstSyntaxHighlightTag::Heading,
        Tag::ListMarker => TypstSyntaxHighlightTag::ListMarker,
        Tag::ListTerm => TypstSyntaxHighlightTag::ListTerm,
        Tag::MathDelimiter => TypstSyntaxHighlightTag::MathDelimiter,
        Tag::MathOperator => TypstSyntaxHighlightTag::MathOperator,
        Tag::MathGroupingParens => TypstSyntaxHighlightTag::MathGroupingParens,
        Tag::Keyword => TypstSyntaxHighlightTag::Keyword,
        Tag::Operator => TypstSyntaxHighlightTag::Operator,
        Tag::Number => TypstSyntaxHighlightTag::Number,
        Tag::String => TypstSyntaxHighlightTag::String,
        Tag::Function => TypstSyntaxHighlightTag::Function,
        Tag::Interpolated => TypstSyntaxHighlightTag::Interpolated,
        Tag::Error => TypstSyntaxHighlightTag::Error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_to_utf16_offsets_count_surrogates() {
        let offsets = byte_to_utf16_offsets("a😀b");
        assert_eq!(offsets[0], 0);
        assert_eq!(offsets[1], 1);
        assert_eq!(offsets[5], 3);
        assert_eq!(offsets[6], 4);
    }

    #[test]
    fn highlight_rejects_invalid_utf16() {
        let source = [0xD800];
        let mut result = TypstSyntaxHighlightResult { spans: ptr::null_mut(), len: 1 };

        let status = typst_syntax_highlight(source.as_ptr(), source.len(), &mut result);

        assert_eq!(status, TypstSyntaxHighlightStatus::InvalidUtf16);
        assert!(result.spans.is_null());
        assert_eq!(result.len, 0);
    }

    #[test]
    fn highlight_reports_utf16_offsets() {
        let source: Vec<u16> = "😀#let x = 1".encode_utf16().collect();
        let mut result = TypstSyntaxHighlightResult { spans: ptr::null_mut(), len: 0 };

        let status = typst_syntax_highlight(source.as_ptr(), source.len(), &mut result);
        assert_eq!(status, TypstSyntaxHighlightStatus::Ok);
        assert!(!result.spans.is_null());

        let spans = unsafe { slice::from_raw_parts(result.spans, result.len) };
        assert!(spans.iter().any(|span| {
            span.tag == TypstSyntaxHighlightTag::Keyword as u32
                && span.start == 3
                && span.end == 6
        }));

        typst_syntax_highlight_result_free(&mut result);
        assert!(result.spans.is_null());
        assert_eq!(result.len, 0);
    }
}
