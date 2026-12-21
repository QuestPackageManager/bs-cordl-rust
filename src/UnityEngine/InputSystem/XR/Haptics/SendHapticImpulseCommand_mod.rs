use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+Haptics+SendHapticImpulseCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR.Haptics", "SendHapticImpulseCommand", feature = "UnityEngine+InputSystem+XR+Haptics+SendHapticImpulseCommand")]
    struct SendHapticImpulseCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<20, u32>,
        }
        consts {
            kSize: i32 = 20i32;
        }
        methods {
            static fn Create(motorChannel: i32, motorAmplitude: f32, motorDuration: f32) -> crate::UnityEngine::InputSystem::XR::Haptics::SendHapticImpulseCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
