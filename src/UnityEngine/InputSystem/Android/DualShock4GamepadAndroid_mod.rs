use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+DualShock4GamepadAndroid")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "DualShock4GamepadAndroid", feature = "UnityEngine+InputSystem+Android+DualShock4GamepadAndroid")]
    class DualShock4GamepadAndroid: crate::UnityEngine::InputSystem::DualShock::DualShockGamepad {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
