use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+DeviceType")]
cordl_type! {
    #[il2cpp("UnityEngine", "DeviceType")]
    enum DeviceType: i32 {
        Console = 2i32,
        Desktop = 3i32,
        Handheld = 1i32,
        Unknown = 0i32,
    }
}
