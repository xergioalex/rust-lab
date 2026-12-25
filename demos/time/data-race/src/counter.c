#include <pthread.h>
#include <stdio.h>

static int visits = 0;

static void *visit(void *unused) {
    (void)unused;
    for (int i = 0; i < 1000000; i++) visits++;
    return NULL;
}

int main(void) {
    pthread_t threads[4];
    for (int i = 0; i < 4; i++) pthread_create(&threads[i], NULL, visit, NULL);
    for (int i = 0; i < 4; i++) pthread_join(threads[i], NULL);
    printf("expected 4000000, counted %d\n", visits);
}
