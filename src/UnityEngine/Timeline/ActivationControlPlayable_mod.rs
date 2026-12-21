use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ActivationControlPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ActivationControlPlayable", feature = "UnityEngine+Timeline+ActivationControlPlayable")]
    class ActivationControlPlayable: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub gameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub postPlayback: crate::UnityEngine::Timeline::ActivationControlPlayable_PostPlaybackState,
            pub m_InitialState: crate::UnityEngine::Timeline::ActivationControlPlayable_InitialState,
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+ActivationControlPlayable+InitialState")]
            pub InitialState = crate::UnityEngine::Timeline::ActivationControlPlayable_InitialState;
            #[cfg(feature = "UnityEngine+Timeline+ActivationControlPlayable+PostPlaybackState")]
            pub PostPlaybackState = crate::UnityEngine::Timeline::ActivationControlPlayable_PostPlaybackState;
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, gameObject: __il::Gc<crate::UnityEngine::GameObject>, postPlaybackState: crate::UnityEngine::Timeline::ActivationControlPlayable_PostPlaybackState) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::ActivationControlPlayable>>;
            ctor fn New();
            virtual(18) fn OnBehaviourPause(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(17) fn OnBehaviourPlay(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(13) fn OnGraphStart(playable: crate::UnityEngine::Playables::Playable);
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, userData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ActivationControlPlayable+InitialState")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ActivationControlPlayable/InitialState")]
    enum ActivationControlPlayable_InitialState: i32 {
        Active = 1i32,
        Inactive = 2i32,
        Unset = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ActivationControlPlayable+PostPlaybackState")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ActivationControlPlayable/PostPlaybackState")]
    enum ActivationControlPlayable_PostPlaybackState: i32 {
        Active = 0i32,
        Inactive = 1i32,
        Revert = 2i32,
    }
}
