#include <stdio.h>
#include "word_counter.h"

int main(void) {
    WordCounter *counter = word_counter_new();
    word_counter_add(counter, "The cat and the hat");
    word_counter_add(counter, "the end");
    unsigned int the = word_counter_get(counter, "the");
    printf("\"the\" appears %u times\n", the);
    word_counter_free(counter);
    return the == 3 ? 0 : 1;
}
