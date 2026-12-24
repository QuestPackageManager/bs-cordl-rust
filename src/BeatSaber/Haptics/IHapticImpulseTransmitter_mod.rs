use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Haptics+IHapticImpulseTransmitter")]
cordl_type! {
    #[il2cpp("BeatSaber.Haptics", "IHapticImpulseTransmitter", feature = "BeatSaber+Haptics+IHapticImpulseTransmitter")]
    interface IHapticImpulseTransmitter, contract = IHapticImpulseTransmitter_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(1) fn StopHaptics();
            virtual(0) fn TriggerHapticPulse(strength: f32, duration: f32);
        }
    }
}
