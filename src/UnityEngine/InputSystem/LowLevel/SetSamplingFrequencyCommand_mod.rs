use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+SetSamplingFrequencyCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "SetSamplingFrequencyCommand", feature = "UnityEngine+InputSystem+LowLevel+SetSamplingFrequencyCommand")]
    struct SetSamplingFrequencyCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<12, u32>,
        }
        consts {
            kSize: i32 = 12i32;
        }
        methods {
            static fn Create(frequency: f32) -> crate::UnityEngine::InputSystem::LowLevel::SetSamplingFrequencyCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
