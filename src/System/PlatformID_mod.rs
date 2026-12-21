use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+PlatformID")]
cordl_type! {
    #[il2cpp("System", "PlatformID")]
    enum PlatformID: i32 {
        MacOSX = 6i32,
        Unix = 4i32,
        Win32NT = 2i32,
        Win32S = 0i32,
        Win32Windows = 1i32,
        WinCE = 3i32,
        Xbox = 5i32,
    }
}
