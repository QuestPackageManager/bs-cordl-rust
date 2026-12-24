use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ColliderBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ColliderBehaviour", feature = "UnityEngine+ProBuilder+ColliderBehaviour")]
    class ColliderBehaviour: crate::UnityEngine::ProBuilder::EntityBehaviour, marker = UnityObject {
        methods {
            virtual(4) fn Initialize();
            ctor fn New();
            virtual(5) fn OnEnterPlayMode();
            virtual(6) fn OnSceneLoaded(scene: crate::UnityEngine::SceneManagement::Scene, mode: crate::UnityEngine::SceneManagement::LoadSceneMode);
            inst fn _ctor() = ".ctor";
        }
    }
}
