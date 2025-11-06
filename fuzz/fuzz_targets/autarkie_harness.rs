#![no_main]

use libfuzzer_sys::fuzz_target;

/* unsafe extern "C" {
    fn harness(a: *const u8, b: usize) -> i32;
} */

fuzz_target!(|data: &[u8]| {
  if data.len() > 48 {
    panic!("123");
  }
/*   unsafe { harness(data.as_ptr(), data.len()); } */
});
