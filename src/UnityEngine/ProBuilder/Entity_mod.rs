use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Entity")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Entity", feature = "UnityEngine+ProBuilder+Entity")]
    class Entity: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_EntityType: crate::UnityEngine::ProBuilder::EntityType,
        }
        consts {
            k_HelpUrl: &'static str = "https://docs.unity3d.com/Packages/com.unity.probuilder@latest";
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn SetEntity(t: crate::UnityEngine::ProBuilder::EntityType);
            inst fn _ctor() = ".ctor";
            inst fn get_entityType() -> crate::UnityEngine::ProBuilder::EntityType;
        }
    }
}
