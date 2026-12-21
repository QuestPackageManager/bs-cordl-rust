use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Haptics+DefaultHapticImpulseTransmitter")]
cordl_type! {
    #[il2cpp("BeatSaber.Haptics", "DefaultHapticImpulseTransmitter", feature = "BeatSaber+Haptics+DefaultHapticImpulseTransmitter")]
    class DefaultHapticImpulseTransmitter: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Haptics::IHapticImpulseTransmitter,
            crate::System::IDisposable,
        }
        fields {
            pub _node: crate::UnityEngine::XR::XRNode,
        }
        methods {
            inst fn Dispose();
            ctor fn New(node: crate::UnityEngine::XR::XRNode);
            inst fn StopHaptics();
            inst fn TriggerHapticPulse(strength: f32, duration: f32);
            inst fn _ctor(node: crate::UnityEngine::XR::XRNode) = ".ctor";
        }
    }
}
