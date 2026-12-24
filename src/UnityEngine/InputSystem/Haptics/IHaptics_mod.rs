use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Haptics+IHaptics")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Haptics", "IHaptics", feature = "UnityEngine+InputSystem+Haptics+IHaptics")]
    interface IHaptics, contract = IHaptics_Methods {
        methods {
            virtual(0) fn PauseHaptics();
            virtual(2) fn ResetHaptics();
            virtual(1) fn ResumeHaptics();
        }
    }
}
