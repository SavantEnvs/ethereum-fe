/* Disable LeakSanitizer at build time (ASan and halting checks stay on); SPEC 6.2 item 15.
   build.sh compiles this and links it into every fuzz binary. */
int __lsan_is_turned_off(void) { return 1; }
