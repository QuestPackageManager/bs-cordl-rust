use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+BasicPlayableBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "BasicPlayableBehaviour", feature = "UnityEngine+Timeline+BasicPlayableBehaviour")]
    class BasicPlayableBehaviour: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::UnityEngine::Playables::IPlayableAsset,
            crate::UnityEngine::Playables::IPlayableBehaviour,
        }
        methods {
            virtual(24) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, owner: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            ctor fn New();
            virtual(21) fn OnBehaviourPause(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(20) fn OnBehaviourPlay(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(16) fn OnGraphStart(playable: crate::UnityEngine::Playables::Playable);
            virtual(17) fn OnGraphStop(playable: crate::UnityEngine::Playables::Playable);
            virtual(18) fn OnPlayableCreate(playable: crate::UnityEngine::Playables::Playable);
            virtual(19) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(22) fn PrepareFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(23) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_duration() -> f64;
            virtual(15) fn get_outputs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::PlayableBinding>>;
        }
    }
}
