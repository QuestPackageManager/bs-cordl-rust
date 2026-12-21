use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputDeviceChange")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputDeviceChange")]
    enum InputDeviceChange: i32 {
        Added = 0i32,
        ConfigurationChanged = 7i32,
        Destroyed = 10i32,
        Disabled = 5i32,
        Disconnected = 2i32,
        Enabled = 4i32,
        HardReset = 9i32,
        Reconnected = 3i32,
        Removed = 1i32,
        SoftReset = 8i32,
        UsageChanged = 6i32,
    }
}
