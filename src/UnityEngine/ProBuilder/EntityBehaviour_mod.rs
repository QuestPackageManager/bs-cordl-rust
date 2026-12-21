use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+EntityBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "EntityBehaviour", feature = "UnityEngine+ProBuilder+EntityBehaviour")]
    class EntityBehaviour: crate::UnityEngine::MonoBehaviour {
        fields {
            pub manageVisibility: bool,
        }
        methods {
            virtual(4) fn Initialize();
            ctor fn New();
            virtual(5) fn OnEnterPlayMode();
            virtual(6) fn OnSceneLoaded(scene: crate::UnityEngine::SceneManagement::Scene, mode: crate::UnityEngine::SceneManagement::LoadSceneMode);
            inst fn SetMaterial(material: __il::Gc<crate::UnityEngine::Material>);
            inst fn _ctor() = ".ctor";
        }
    }
}
