use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioMixerPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioMixerPlayable", feature = "UnityEngine+Audio+AudioMixerPlayable")]
    struct AudioMixerPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Audio::AudioMixerPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32, normalizeInputVolumes: bool) -> crate::UnityEngine::Audio::AudioMixerPlayable;
            static fn CreateAudioMixerPlayableInternal(graph: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, normalizeInputVolumes: bool, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            static fn CreateHandle(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32, normalizeInputVolumes: bool) -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn Equals(other: crate::UnityEngine::Audio::AudioMixerPlayable) -> bool;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
            static fn op_Explicit(playable: crate::UnityEngine::Playables::Playable) -> crate::UnityEngine::Audio::AudioMixerPlayable;
            static fn op_Implicit(playable: crate::UnityEngine::Audio::AudioMixerPlayable) -> crate::UnityEngine::Playables::Playable;
        }
    }
}
