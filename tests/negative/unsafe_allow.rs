// Faulty file (SD-T06): lifting the ban locally must fail too.
#![allow(unsafe_code)]
pub fn read(p: *const u8) -> u8 {
    unsafe { *p }
}
