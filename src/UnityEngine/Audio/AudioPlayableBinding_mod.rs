use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioPlayableBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioPlayableBinding", feature = "UnityEngine+Audio+AudioPlayableBinding")]
    class AudioPlayableBinding: __il::Il2CppObject {
        methods {
            static fn Create(name: __il::Gc<__il::Il2CppString>, key: __il::Gc<crate::UnityEngine::Object>) -> crate::UnityEngine::Playables::PlayableBinding;
            static fn CreateAudioOutput(graph: crate::UnityEngine::Playables::PlayableGraph, name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Playables::PlayableOutput;
        }
    }
}
