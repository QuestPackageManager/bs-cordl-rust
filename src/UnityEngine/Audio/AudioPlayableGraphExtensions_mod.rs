use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioPlayableGraphExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioPlayableGraphExtensions", feature = "UnityEngine+Audio+AudioPlayableGraphExtensions")]
    class AudioPlayableGraphExtensions: __il::Il2CppObject {
        methods {
            static fn InternalCreateAudioOutput(graph: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, name: __il::Gc<__il::Il2CppString>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> bool;
            static fn InternalCreateAudioOutput_Injected(graph: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> bool;
        }
    }
}
