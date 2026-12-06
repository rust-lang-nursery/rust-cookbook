#include <stdio.h>
#include "words.h"

int main(void) {
    const char *text = "the quick brown fox";
    int words = count_words(text);
    printf("\"%s\" has %d words\n", text, words);
    return words == 4 ? 0 : 1;
}
