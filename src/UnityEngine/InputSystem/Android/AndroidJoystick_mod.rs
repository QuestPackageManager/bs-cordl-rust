use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+AndroidJoystick")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android", "AndroidJoystick", feature = "UnityEngine+InputSystem+Android+AndroidJoystick")]
    class AndroidJoystick: crate::UnityEngine::InputSystem::Joystick {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
