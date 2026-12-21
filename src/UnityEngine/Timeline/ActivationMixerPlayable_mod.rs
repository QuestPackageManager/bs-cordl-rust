use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ActivationMixerPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ActivationMixerPlayable", feature = "UnityEngine+Timeline+ActivationMixerPlayable")]
    class ActivationMixerPlayable: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub m_PostPlaybackState: crate::UnityEngine::Timeline::ActivationTrack_PostPlaybackState,
            pub m_BoundGameObjectInitialStateIsActive: bool,
            pub m_BoundGameObject: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, inputCount: i32) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::ActivationMixerPlayable>>;
            ctor fn New();
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_postPlaybackState() -> crate::UnityEngine::Timeline::ActivationTrack_PostPlaybackState;
            inst fn set_postPlaybackState(value: crate::UnityEngine::Timeline::ActivationTrack_PostPlaybackState);
        }
    }
}
