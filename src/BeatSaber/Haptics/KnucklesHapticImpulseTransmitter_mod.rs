use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Haptics+KnucklesHapticImpulseTransmitter")]
cordl_type! {
    #[il2cpp("BeatSaber.Haptics", "KnucklesHapticImpulseTransmitter", feature = "BeatSaber+Haptics+KnucklesHapticImpulseTransmitter")]
    class KnucklesHapticImpulseTransmitter: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Haptics::IHapticImpulseTransmitter,
            crate::System::IDisposable,
        }
        fields {
            pub _coroutineRunner: __il::Gc<crate::UnityEngine::MonoBehaviour>,
            pub _hapticsCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
            pub _node: crate::UnityEngine::XR::XRNode,
            pub _remainingTime: f32,
            pub _amplitude: f32,
        }
        consts {
            kRate: f32 = 0.0125f32;
        }
        methods {
            inst fn Dispose();
            inst fn HapticsCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(node: crate::UnityEngine::XR::XRNode, coroutineRunner: __il::Gc<crate::UnityEngine::MonoBehaviour>);
            inst fn StopHaptics();
            inst fn TriggerHapticPulse(strength: f32, duration: f32);
            inst fn _ctor(node: crate::UnityEngine::XR::XRNode, coroutineRunner: __il::Gc<crate::UnityEngine::MonoBehaviour>) = ".ctor";
        }
    }
}
