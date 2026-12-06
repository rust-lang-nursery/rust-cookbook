#ifndef WORDS_H
#define WORDS_H

/* Counts the whitespace-separated words in `text`, a NUL-terminated UTF-8
 * string. Returns -1 if `text` is NULL or is not valid UTF-8. */
int count_words(const char *text);

#endif
