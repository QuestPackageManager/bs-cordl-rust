use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Haptics+DualMotorRumble")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Haptics", "DualMotorRumble", feature = "UnityEngine+InputSystem+Haptics+DualMotorRumble")]
    struct DualMotorRumble {
        fields {
            pub _lowFrequencyMotorSpeed_k__BackingField: f32,
            pub _highFrequencyMotorSpeed_k__BackingField: f32,
        }
        methods {
            inst fn PauseHaptics(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn ResetHaptics(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn ResumeHaptics(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn SetMotorSpeeds(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, lowFrequency: f32, highFrequency: f32);
            inst fn get_highFrequencyMotorSpeed() -> f32;
            inst fn get_isRumbling() -> bool;
            inst fn get_lowFrequencyMotorSpeed() -> f32;
            inst fn set_highFrequencyMotorSpeed(value: f32);
            inst fn set_lowFrequencyMotorSpeed(value: f32);
        }
    }
}
