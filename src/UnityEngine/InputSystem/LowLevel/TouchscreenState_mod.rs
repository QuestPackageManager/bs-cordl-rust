use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+TouchscreenState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "TouchscreenState", feature = "UnityEngine+InputSystem+LowLevel+TouchscreenState")]
    struct TouchscreenState, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<616, u8>,
        }
        accessors {
            safe fn primaryTouchData, set_primaryTouchData: crate::UnityEngine::InputSystem::LowLevel::TouchscreenState__primaryTouchData_e__FixedBuffer = 0x0;
            safe fn touchData, set_touchData: crate::UnityEngine::InputSystem::LowLevel::TouchscreenState__touchData_e__FixedBuffer = 0x38;
        }
        consts {
            MaxTouches: i32 = 10i32;
            kTouchDataOffset: i32 = 56i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+TouchscreenState+_primaryTouchData_e__FixedBuffer")]
            pub _primaryTouchData_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::TouchscreenState__primaryTouchData_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+TouchscreenState+_touchData_e__FixedBuffer")]
            pub _touchData_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::TouchscreenState__touchData_e__FixedBuffer;
        }
        methods {
            static fn get_Format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_primaryTouch() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_touches() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+TouchscreenState+_primaryTouchData_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "TouchscreenState/<primaryTouchData>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+TouchscreenState+_primaryTouchData_e__FixedBuffer")]
    struct TouchscreenState__primaryTouchData_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<55, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+TouchscreenState+_touchData_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "TouchscreenState/<touchData>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+TouchscreenState+_touchData_e__FixedBuffer")]
    struct TouchscreenState__touchData_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<559, u8>,
        }
    }
}
