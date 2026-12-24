use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ActivationTrack")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ActivationTrack", feature = "UnityEngine+Timeline+ActivationTrack")]
    class ActivationTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        fields {
            pub m_PostPlaybackState: crate::UnityEngine::Timeline::ActivationTrack_PostPlaybackState,
            pub m_ActivationMixer: __il::Gc<crate::UnityEngine::Timeline::ActivationMixerPlayable>,
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+ActivationTrack+PostPlaybackState")]
            pub PostPlaybackState = crate::UnityEngine::Timeline::ActivationTrack_PostPlaybackState;
        }
        methods {
            virtual(33) fn CanCompileClips() -> bool;
            virtual(24) fn CreateTrackMixer(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, inputCount: i32) -> crate::UnityEngine::Playables::Playable;
            virtual(29) fn GatherProperties(director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>, driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>);
            ctor fn New();
            virtual(30) fn OnCreateClip(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>);
            inst fn UpdateTrackMode();
            inst fn _ctor() = ".ctor";
            inst fn get_postPlaybackState() -> crate::UnityEngine::Timeline::ActivationTrack_PostPlaybackState;
            inst fn set_postPlaybackState(value: crate::UnityEngine::Timeline::ActivationTrack_PostPlaybackState);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ActivationTrack+PostPlaybackState")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ActivationTrack/PostPlaybackState")]
    enum ActivationTrack_PostPlaybackState: i32 {
        Active = 0i32,
        Inactive = 1i32,
        LeaveAsIs = 3i32,
        Revert = 2i32,
    }
}
