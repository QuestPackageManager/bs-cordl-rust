use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XInput+IXboxOneRumble")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XInput", "IXboxOneRumble", feature = "UnityEngine+InputSystem+XInput+IXboxOneRumble")]
    interface IXboxOneRumble, contract = IXboxOneRumble_Methods {
        implements {
            crate::UnityEngine::InputSystem::Haptics::IDualMotorRumble,
            crate::UnityEngine::InputSystem::Haptics::IHaptics,
        }
        methods {
            virtual(0) fn SetMotorSpeeds(lowFrequency: f32, highFrequency: f32, leftTrigger: f32, rightTrigger: f32);
        }
    }
}
