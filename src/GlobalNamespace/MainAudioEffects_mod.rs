use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainAudioEffects")]
cordl_type! {
    #[il2cpp("", "MainAudioEffects", feature = "MainAudioEffects")]
    class MainAudioEffects: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioLowPassFilter: __il::Gc<crate::UnityEngine::AudioLowPassFilter>,
            pub _smooth: f32,
            pub _targetFrequency: f32,
        }
        consts {
            kDefaultCutoffFrequency: i32 = 22000i32;
            kLowPassCutoffFrequency: i32 = 150i32;
        }
        methods {
            inst fn LateUpdate();
            ctor fn New();
            inst fn ResumeNormalSound();
            inst fn Start();
            inst fn TriggerLowPass();
            inst fn _ctor() = ".ctor";
        }
    }
}
