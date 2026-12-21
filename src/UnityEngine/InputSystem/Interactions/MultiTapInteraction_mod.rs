use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Interactions+MultiTapInteraction+TapPhase")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Interactions", "MultiTapInteraction/TapPhase")]
    enum MultiTapInteraction_TapPhase: i32 {
        None = 0i32,
        WaitingForNextPress = 2i32,
        WaitingForNextRelease = 1i32,
    }
}
