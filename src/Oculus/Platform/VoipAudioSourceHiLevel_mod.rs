use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+VoipAudioSourceHiLevel")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "VoipAudioSourceHiLevel", feature = "Oculus+Platform+VoipAudioSourceHiLevel")]
    class VoipAudioSourceHiLevel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub initialPlaybackDelayMS: i32,
            pub audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub peakAmplitude: f32,
            pub pcmSource: __il::Gc<crate::Oculus::Platform::IVoipPCMSource>,
        }
        types {
            #[cfg(feature = "Oculus+Platform+VoipAudioSourceHiLevel+FilterReadDelegate")]
            pub FilterReadDelegate = crate::Oculus::Platform::VoipAudioSourceHiLevel_FilterReadDelegate;
        }
        methods {
            inst fn Awake();
            virtual(4) fn CreatePCMSource();
            static fn MSToElements(ms: i32) -> i32;
            ctor fn New();
            inst fn SampleRateToEnum(rate: i32) -> crate::Oculus::Platform::VoipSampleRate;
            inst fn Start();
            inst fn Stop();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn set_senderID(value: u64);
        }
    }
}
#[cfg(feature = "cordl_class_Oculus+Platform+VoipAudioSourceHiLevel+FilterReadDelegate")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "VoipAudioSourceHiLevel/FilterReadDelegate", feature = "Oculus+Platform+VoipAudioSourceHiLevel+FilterReadDelegate")]
    class VoipAudioSourceHiLevel_FilterReadDelegate: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub parent: __il::Gc<crate::Oculus::Platform::VoipAudioSourceHiLevel>,
            pub scratchBuffer: __il::Gc<__il::Il2CppArray<f32>>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnAudioFilterRead(data: __il::Gc<__il::Il2CppArray<f32>>, channels: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
