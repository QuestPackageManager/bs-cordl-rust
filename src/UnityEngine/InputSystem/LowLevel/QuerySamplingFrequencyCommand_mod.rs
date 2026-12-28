use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QuerySamplingFrequencyCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QuerySamplingFrequencyCommand", feature = "UnityEngine+InputSystem+LowLevel+QuerySamplingFrequencyCommand")]
    struct QuerySamplingFrequencyCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<12, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn frequency, set_frequency: f32 = 0x8;
        }
        consts {
            kSize: i32 = 12i32;
        }
        methods {
            static fn Create() -> crate::UnityEngine::InputSystem::LowLevel::QuerySamplingFrequencyCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
