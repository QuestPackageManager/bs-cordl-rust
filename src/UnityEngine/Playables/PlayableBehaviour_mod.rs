use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableBehaviour", feature = "UnityEngine+Playables+PlayableBehaviour")]
    class PlayableBehaviour: __il::Il2CppObject, contract = PlayableBehaviour_Methods {
        implements {
            crate::System::ICloneable,
            crate::UnityEngine::Playables::IPlayableBehaviour,
        }
        methods {
            virtual(21) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            virtual(18) fn OnBehaviourPause(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(17) fn OnBehaviourPlay(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(13) fn OnGraphStart(playable: crate::UnityEngine::Playables::Playable);
            virtual(14) fn OnGraphStop(playable: crate::UnityEngine::Playables::Playable);
            virtual(15) fn OnPlayableCreate(playable: crate::UnityEngine::Playables::Playable);
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(19) fn PrepareFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
