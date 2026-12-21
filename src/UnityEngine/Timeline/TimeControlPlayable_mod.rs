use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimeControlPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimeControlPlayable", feature = "UnityEngine+Timeline+TimeControlPlayable")]
    class TimeControlPlayable: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub m_timeControl: __il::Gc<crate::UnityEngine::Timeline::ITimeControl>,
            pub m_started: bool,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, timeControl: __il::Gc<crate::UnityEngine::Timeline::ITimeControl>) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::TimeControlPlayable>>;
            inst fn Initialize(timeControl: __il::Gc<crate::UnityEngine::Timeline::ITimeControl>);
            ctor fn New();
            virtual(18) fn OnBehaviourPause(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(17) fn OnBehaviourPlay(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(19) fn PrepareFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            inst fn _ctor() = ".ctor";
        }
    }
}
