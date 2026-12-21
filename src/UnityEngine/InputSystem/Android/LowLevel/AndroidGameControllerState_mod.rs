use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android.LowLevel", "AndroidGameControllerState", feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState")]
    struct AndroidGameControllerState {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            pub buttons: crate::UnityEngine::InputSystem::Android::LowLevel::AndroidGameControllerState__buttons_e__FixedBuffer,
            pub axis: crate::UnityEngine::InputSystem::Android::LowLevel::AndroidGameControllerState__axis_e__FixedBuffer,
        }
        consts {
            MaxAxes: i32 = 48i32;
            MaxButtons: i32 = 220i32;
            kAxisOffset: u32 = 28u32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState+Variants")]
            pub Variants = crate::UnityEngine::InputSystem::Android::LowLevel::AndroidGameControllerState_Variants;
            #[cfg(feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState+_axis_e__FixedBuffer")]
            pub _axis_e__FixedBuffer = crate::UnityEngine::InputSystem::Android::LowLevel::AndroidGameControllerState__axis_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState+_buttons_e__FixedBuffer")]
            pub _buttons_e__FixedBuffer = crate::UnityEngine::InputSystem::Android::LowLevel::AndroidGameControllerState__buttons_e__FixedBuffer;
        }
        methods {
            inst fn WithAxis(axis: crate::UnityEngine::InputSystem::Android::LowLevel::AndroidAxis, value: f32) -> crate::UnityEngine::InputSystem::Android::LowLevel::AndroidGameControllerState;
            inst fn WithButton(code: crate::UnityEngine::InputSystem::Android::LowLevel::AndroidKeyCode, value: bool) -> crate::UnityEngine::InputSystem::Android::LowLevel::AndroidGameControllerState;
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState+Variants"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android.LowLevel", "AndroidGameControllerState/Variants", feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState+Variants")]
    class AndroidGameControllerState_Variants: __il::Il2CppObject {
        consts {
            DPadAxes: &'static str = "DpadAxes";
            DPadButtons: &'static str = "DpadButtons";
            Gamepad: &'static str = "Gamepad";
            Joystick: &'static str = "Joystick";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState+_axis_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android.LowLevel", "AndroidGameControllerState/<axis>e__FixedBuffer", feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState+_axis_e__FixedBuffer")]
    struct AndroidGameControllerState__axis_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<188, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState+_buttons_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android.LowLevel", "AndroidGameControllerState/<buttons>e__FixedBuffer", feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidGameControllerState+_buttons_e__FixedBuffer")]
    struct AndroidGameControllerState__buttons_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u32,
            __cordl_padding: crate::__cordl::Padding<24, u8>,
        }
    }
}
