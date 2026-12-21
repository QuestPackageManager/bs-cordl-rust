use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+OperatingSystemFamily")]
cordl_type! {
    #[il2cpp("UnityEngine", "OperatingSystemFamily")]
    enum OperatingSystemFamily: i32 {
        Linux = 3i32,
        MacOSX = 1i32,
        Other = 0i32,
        Windows = 2i32,
    }
}
