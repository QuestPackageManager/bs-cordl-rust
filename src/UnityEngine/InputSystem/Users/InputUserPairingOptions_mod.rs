use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUserPairingOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUserPairingOptions")]
    enum InputUserPairingOptions: i32 {
        ForceNoPlatformUserAccountSelection = 2i32,
        ForcePlatformUserAccountSelection = 1i32,
        None = 0i32,
        UnpairCurrentDevicesFromUser = 8i32,
    }
}
