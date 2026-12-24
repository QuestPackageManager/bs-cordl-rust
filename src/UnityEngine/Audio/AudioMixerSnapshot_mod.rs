use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioMixerSnapshot")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioMixerSnapshot", feature = "UnityEngine+Audio+AudioMixerSnapshot")]
    class AudioMixerSnapshot: crate::UnityEngine::Object, marker = UnityObject {
        implements {
            crate::UnityEngine::Internal::ISubAssetNotDuplicatable,
        }
        methods {
            ctor fn New();
            inst fn TransitionTo(timeToReach: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_audioMixer() -> __il::Gc<crate::UnityEngine::Audio::AudioMixer>;
            static fn get_audioMixer_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
        }
    }
}
