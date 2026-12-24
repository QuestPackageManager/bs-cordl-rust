use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassLightTypeSO")]
cordl_type! {
    #[il2cpp("", "BloomPrePassLightTypeSO", feature = "BloomPrePassLightTypeSO")]
    class BloomPrePassLightTypeSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _renderingPriority: i32,
            pub _material: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_renderingPriority() -> i32;
        }
    }
}
