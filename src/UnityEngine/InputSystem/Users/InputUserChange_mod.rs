use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUserChange")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUserChange")]
    enum InputUserChange: i32 {
        AccountChanged = 6i32,
        AccountNameChanged = 7i32,
        AccountSelectionCanceled = 9i32,
        AccountSelectionComplete = 10i32,
        AccountSelectionInProgress = 8i32,
        Added = 0i32,
        ControlSchemeChanged = 11i32,
        ControlsChanged = 12i32,
        DeviceLost = 4i32,
        DevicePaired = 2i32,
        DeviceRegained = 5i32,
        DeviceUnpaired = 3i32,
        Removed = 1i32,
    }
}
