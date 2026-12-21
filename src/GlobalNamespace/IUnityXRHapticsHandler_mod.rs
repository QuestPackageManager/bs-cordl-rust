use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IUnityXRHapticsHandler")]
cordl_type! {
    #[il2cpp("", "IUnityXRHapticsHandler", feature = "IUnityXRHapticsHandler")]
    interface IUnityXRHapticsHandler {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(1) fn StopHaptics();
            virtual(0) fn TriggerHapticPulse(strength: f32, duration: f32);
        }
    }
}
