use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+EntityBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "EntityBehaviour", feature = "UnityEngine+ProBuilder+EntityBehaviour")]
    class EntityBehaviour: crate::UnityEngine::MonoBehaviour, contract = EntityBehaviour_Methods, marker = UnityObject {
        fields {
            pub manageVisibility: bool,
        }
        methods {
            abstract(4) fn Initialize();
            ctor fn New();
            abstract(5) fn OnEnterPlayMode();
            abstract(6) fn OnSceneLoaded(scene: crate::UnityEngine::SceneManagement::Scene, mode: crate::UnityEngine::SceneManagement::LoadSceneMode);
            inst fn SetMaterial(material: __il::Gc<crate::UnityEngine::Material>);
            inst fn _ctor() = ".ctor";
        }
    }
}
