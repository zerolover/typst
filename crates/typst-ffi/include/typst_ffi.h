#ifndef TYPST_FFI_H
#define TYPST_FFI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef enum TypstSyntaxHighlightStatus {
  TYPST_SYNTAX_HIGHLIGHT_OK = 0,
  TYPST_SYNTAX_HIGHLIGHT_NULL_ARGUMENT = 1,
  TYPST_SYNTAX_HIGHLIGHT_INVALID_UTF16 = 2,
  TYPST_SYNTAX_HIGHLIGHT_PANIC = 3,
} TypstSyntaxHighlightStatus;

typedef enum TypstSyntaxHighlightTag {
  TYPST_SYNTAX_TAG_COMMENT = 0,
  TYPST_SYNTAX_TAG_PUNCTUATION = 1,
  TYPST_SYNTAX_TAG_ESCAPE = 2,
  TYPST_SYNTAX_TAG_STRONG = 3,
  TYPST_SYNTAX_TAG_EMPH = 4,
  TYPST_SYNTAX_TAG_LINK = 5,
  TYPST_SYNTAX_TAG_RAW = 6,
  TYPST_SYNTAX_TAG_LABEL = 7,
  TYPST_SYNTAX_TAG_REF = 8,
  TYPST_SYNTAX_TAG_HEADING = 9,
  TYPST_SYNTAX_TAG_LIST_MARKER = 10,
  TYPST_SYNTAX_TAG_LIST_TERM = 11,
  TYPST_SYNTAX_TAG_MATH_DELIMITER = 12,
  TYPST_SYNTAX_TAG_MATH_OPERATOR = 13,
  TYPST_SYNTAX_TAG_MATH_GROUPING_PARENS = 14,
  TYPST_SYNTAX_TAG_KEYWORD = 15,
  TYPST_SYNTAX_TAG_OPERATOR = 16,
  TYPST_SYNTAX_TAG_NUMBER = 17,
  TYPST_SYNTAX_TAG_STRING = 18,
  TYPST_SYNTAX_TAG_FUNCTION = 19,
  TYPST_SYNTAX_TAG_INTERPOLATED = 20,
  TYPST_SYNTAX_TAG_ERROR = 21,
} TypstSyntaxHighlightTag;

typedef struct TypstSyntaxHighlightSpan {
  uint64_t start;
  uint64_t end;
  uint32_t tag;
} TypstSyntaxHighlightSpan;

typedef struct TypstSyntaxHighlightResult {
  TypstSyntaxHighlightSpan* spans;
  size_t len;
} TypstSyntaxHighlightResult;

TypstSyntaxHighlightStatus typst_syntax_highlight(
  const uint16_t* source,
  size_t source_len,
  TypstSyntaxHighlightResult* out
);

void typst_syntax_highlight_result_free(TypstSyntaxHighlightResult* result);

#ifdef __cplusplus
}
#endif

#endif
