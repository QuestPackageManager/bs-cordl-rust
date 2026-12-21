use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+FocusType")]
cordl_type! {
    #[il2cpp("UnityEngine", "FocusType")]
    enum FocusType: i32 {
        Keyboard = 1i32,
        Native = 0i32,
        Passive = 2i32,
    }
}
