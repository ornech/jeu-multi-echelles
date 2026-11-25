// Faulty file (SD-T06): an unsafe block must fail the build.
pub fn read(p: *const u8) -> u8 {
    unsafe { *p }
}
