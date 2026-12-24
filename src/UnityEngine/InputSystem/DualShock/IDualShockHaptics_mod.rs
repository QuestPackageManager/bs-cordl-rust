use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+DualShock+IDualShockHaptics")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.DualShock", "IDualShockHaptics", feature = "UnityEngine+InputSystem+DualShock+IDualShockHaptics")]
    interface IDualShockHaptics, contract = IDualShockHaptics_Methods {
        implements {
            crate::UnityEngine::InputSystem::Haptics::IDualMotorRumble,
            crate::UnityEngine::InputSystem::Haptics::IHaptics,
        }
        methods {
            virtual(0) fn SetLightBarColor(color: crate::UnityEngine::Color);
        }
    }
}
