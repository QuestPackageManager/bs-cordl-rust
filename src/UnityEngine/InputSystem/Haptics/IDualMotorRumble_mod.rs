use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Haptics+IDualMotorRumble")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Haptics", "IDualMotorRumble", feature = "UnityEngine+InputSystem+Haptics+IDualMotorRumble")]
    interface IDualMotorRumble, contract = IDualMotorRumble_Methods {
        implements {
            crate::UnityEngine::InputSystem::Haptics::IHaptics,
        }
        methods {
            virtual(0) fn SetMotorSpeeds(lowFrequency: f32, highFrequency: f32);
        }
    }
}
