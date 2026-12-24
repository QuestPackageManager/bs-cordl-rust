use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+IPlayableBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "IPlayableBehaviour", feature = "UnityEngine+Playables+IPlayableBehaviour")]
    interface IPlayableBehaviour, contract = IPlayableBehaviour_Methods {
        methods {
            virtual(5) fn OnBehaviourPause(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(4) fn OnBehaviourPlay(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(0) fn OnGraphStart(playable: crate::UnityEngine::Playables::Playable);
            virtual(1) fn OnGraphStop(playable: crate::UnityEngine::Playables::Playable);
            virtual(2) fn OnPlayableCreate(playable: crate::UnityEngine::Playables::Playable);
            virtual(3) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(6) fn PrepareFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(7) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
        }
    }
}
