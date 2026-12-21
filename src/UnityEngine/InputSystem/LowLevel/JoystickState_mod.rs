use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+JoystickState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "JoystickState", feature = "UnityEngine+InputSystem+LowLevel+JoystickState")]
    struct JoystickState {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            pub buttons: i32,
            pub stick: crate::UnityEngine::Vector2,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+JoystickState+Button")]
            pub Button = crate::UnityEngine::InputSystem::LowLevel::JoystickState_Button;
        }
        methods {
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            static fn get_kFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+JoystickState+Button")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "JoystickState/Button")]
    enum JoystickState_Button: i32 {
        HatSwitchDown = 1i32,
        HatSwitchLeft = 2i32,
        HatSwitchRight = 3i32,
        HatSwitchUp = 0i32,
        Trigger = 4i32,
    }
}
