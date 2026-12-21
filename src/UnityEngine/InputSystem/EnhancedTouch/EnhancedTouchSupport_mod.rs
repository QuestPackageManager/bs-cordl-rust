use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+EnhancedTouch+EnhancedTouchSupport")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.EnhancedTouch", "EnhancedTouchSupport", feature = "UnityEngine+InputSystem+EnhancedTouch+EnhancedTouchSupport")]
    class EnhancedTouchSupport: __il::Il2CppObject {
        methods {
            static fn CheckEnabled();
            static fn Disable();
            static fn Enable();
            static fn OnDeviceChange(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, change: crate::UnityEngine::InputSystem::InputDeviceChange);
            static fn OnSettingsChange();
            static fn Reset();
            static fn SetUpState();
            static fn TearDownState();
            static fn get_enabled() -> bool;
        }
    }
}
