use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+DirectorControlPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "DirectorControlPlayable", feature = "UnityEngine+Timeline+DirectorControlPlayable")]
    class DirectorControlPlayable: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
            pub pauseAction: crate::UnityEngine::Timeline::DirectorControlPlayable_PauseAction,
            pub m_SyncTime: bool,
            pub m_AssetDuration: f64,
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+DirectorControlPlayable+PauseAction")]
            pub PauseAction = crate::UnityEngine::Timeline::DirectorControlPlayable_PauseAction;
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::DirectorControlPlayable>>;
            inst fn DetectDiscontinuity(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData) -> bool;
            inst fn DetectOutOfSync(playable: crate::UnityEngine::Playables::Playable) -> bool;
            ctor fn New();
            virtual(18) fn OnBehaviourPause(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(17) fn OnBehaviourPlay(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(19) fn PrepareFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn SyncSpeed(speed: f64);
            inst fn SyncStart(graph: crate::UnityEngine::Playables::PlayableGraph, _cordl_time: f64);
            inst fn SyncStop(graph: crate::UnityEngine::Playables::PlayableGraph, _cordl_time: f64);
            inst fn UpdateTime(playable: crate::UnityEngine::Playables::Playable);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+DirectorControlPlayable+PauseAction")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "DirectorControlPlayable/PauseAction")]
    enum DirectorControlPlayable_PauseAction: i32 {
        PauseDirector = 1i32,
        StopDirector = 0i32,
    }
}
