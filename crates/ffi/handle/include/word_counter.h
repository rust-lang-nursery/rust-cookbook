#ifndef WORD_COUNTER_H
#define WORD_COUNTER_H

/* Declared but never defined: C can hold a pointer to one, not look inside. */
typedef struct WordCounter WordCounter;

/* Returns a new counter, which the caller must pass to word_counter_free. */
WordCounter *word_counter_new(void);

/* Adds the words in `text`. Returns 0, or -1 on a NULL or non-UTF-8 argument.
 */
int word_counter_add(WordCounter *counter, const char *text);

/* How many times `word` has been added. */
unsigned int word_counter_get(const WordCounter *counter, const char *word);

/* Frees the counter. NULL is allowed. */
void word_counter_free(WordCounter *counter);

#endif
