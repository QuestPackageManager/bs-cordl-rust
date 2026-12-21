use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+CapsLockState")]
cordl_type! {
    #[il2cpp("HMUI", "CapsLockState")]
    enum CapsLockState: i32 {
        Lowercase = 0i32,
        Uppercase = 2i32,
        UppercaseOnce = 1i32,
    }
}
