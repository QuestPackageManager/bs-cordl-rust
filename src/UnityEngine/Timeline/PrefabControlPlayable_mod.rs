use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+PrefabControlPlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "PrefabControlPlayable", feature = "UnityEngine+Timeline+PrefabControlPlayable")]
    class PrefabControlPlayable: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub m_Instance: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, prefabGameObject: __il::Gc<crate::UnityEngine::GameObject>, parentTransform: __il::Gc<crate::UnityEngine::Transform>) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::PrefabControlPlayable>>;
            inst fn Initialize(prefabGameObject: __il::Gc<crate::UnityEngine::GameObject>, parentTransform: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New();
            virtual(18) fn OnBehaviourPause(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(17) fn OnBehaviourPlay(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            static fn SetHideFlagsRecursive(gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_prefabInstance() -> __il::Gc<crate::UnityEngine::GameObject>;
        }
    }
}
