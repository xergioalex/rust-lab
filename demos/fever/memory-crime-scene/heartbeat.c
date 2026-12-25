/* A server that repeats what you say, and trusts the length that you declare.
 * It is wrong on purpose, and it only runs inside WebAssembly, where the
 * memory that it can read is its own. Every secret here is invented. */

typedef unsigned char byte;
typedef unsigned long size;

/* The memory of the server: your message, and after it whatever was there. */
static byte memory[256];
static byte buffer[4096];

static const char neighbors[] =
    " user=ana; password=correct-horse-battery; card=0000-0000-0000-0000; ";

__attribute__((export_name("message"))) byte *message(void) { return memory; }
__attribute__((export_name("answer"))) byte *answer(void) { return buffer; }

__attribute__((export_name("arrive"))) void arrive(size length) {
  for (size i = 0; i < sizeof(neighbors) - 1 && length + i < sizeof(memory); i++)
    memory[length + i] = neighbors[i];
}

/* The bug is what is missing: nobody compares `declared` with the message. */
__attribute__((export_name("echo"))) size echo(size declared) {
  for (size i = 0; i < declared; i++)
    buffer[i] = memory[i];
  return declared;
}
