use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+TouchFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "TouchFlags")]
    enum TouchFlags: u8 {
        BeganInSameFrame = 128u8,
        IndirectTouch = 1u8,
        OrphanedPrimaryTouch = 64u8,
        PrimaryTouch = 8u8,
        TapPress = 16u8,
        TapRelease = 32u8,
    }
}
