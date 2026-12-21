use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+AudioClipPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "AudioClipPlayable", feature = "UnityEngine+Audio+AudioClipPlayable")]
    struct AudioClipPlayable {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Audio::AudioClipPlayable>,
            crate::UnityEngine::Playables::IPlayable,
        }
        fields {
            pub m_Handle: crate::UnityEngine::Playables::PlayableHandle,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, clip: __il::Gc<crate::UnityEngine::AudioClip>, looping: bool) -> crate::UnityEngine::Audio::AudioClipPlayable;
            static fn CreateHandle(graph: crate::UnityEngine::Playables::PlayableGraph, clip: __il::Gc<crate::UnityEngine::AudioClip>, looping: bool) -> crate::UnityEngine::Playables::PlayableHandle;
            inst fn Equals(other: crate::UnityEngine::Audio::AudioClipPlayable) -> bool;
            inst fn GetClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
            static fn GetClipInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> __il::Gc<crate::UnityEngine::AudioClip>;
            static fn GetClipInternal_Injected(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> crate::System::IntPtr;
            inst fn GetClipPositionSec() -> f32;
            static fn GetClipPositionSecInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> f32;
            inst fn GetHandle() -> crate::UnityEngine::Playables::PlayableHandle;
            static fn GetIsChannelPlayingInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            inst fn GetLooped() -> bool;
            static fn GetLoopedInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            static fn GetPauseDelayInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> f64;
            inst fn GetPauseDelay_0() -> f64 = "GetPauseDelay";
            inst fn GetPauseDelay_f64_1(value: f64) = "GetPauseDelay";
            inst fn GetSpatialBlend() -> f32;
            static fn GetSpatialBlendInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> f32;
            inst fn GetStartDelay() -> f64;
            static fn GetStartDelayInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> f64;
            inst fn GetStereoPan() -> f32;
            static fn GetStereoPanInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> f32;
            inst fn GetVolume() -> f32;
            static fn GetVolumeInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> f32;
            static fn InternalCreateAudioClipPlayable(graph: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, clip: __il::Gc<crate::UnityEngine::AudioClip>, looping: bool, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            static fn InternalCreateAudioClipPlayable_Injected(graph: __il::ByRefMut<crate::UnityEngine::Playables::PlayableGraph>, clip: crate::System::IntPtr, looping: bool, handle: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            inst fn IsChannelPlaying() -> bool;
            inst fn IsPlaying() -> bool;
            inst fn Seek_f64_1(startTime: f64, startDelay: f64, duration: f64) = "Seek";
            inst fn Seek_f64_f64_0(startTime: f64, startDelay: f64) = "Seek";
            inst fn SetClip(value: __il::Gc<crate::UnityEngine::AudioClip>);
            static fn SetClipInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, clip: __il::Gc<crate::UnityEngine::AudioClip>);
            static fn SetClipInternal_Injected(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, clip: crate::System::IntPtr);
            inst fn SetLooped(value: bool);
            static fn SetLoopedInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, looped: bool);
            static fn SetPauseDelayInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, delay: f64);
            inst fn SetSpatialBlend(value: f32);
            static fn SetSpatialBlendInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, spatialBlend: f32);
            inst fn SetStartDelay(value: f64);
            static fn SetStartDelayInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, delay: f64);
            inst fn SetStereoPan(value: f32);
            static fn SetStereoPanInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, stereoPan: f32);
            inst fn SetVolume(value: f32);
            static fn SetVolumeInternal(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>, volume: f32);
            static fn ValidateType(hdl: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>) -> bool;
            inst fn _ctor(handle: crate::UnityEngine::Playables::PlayableHandle) = ".ctor";
            static fn op_Explicit(playable: crate::UnityEngine::Playables::Playable) -> crate::UnityEngine::Audio::AudioClipPlayable;
            static fn op_Implicit(playable: crate::UnityEngine::Audio::AudioClipPlayable) -> crate::UnityEngine::Playables::Playable;
        }
    }
}
