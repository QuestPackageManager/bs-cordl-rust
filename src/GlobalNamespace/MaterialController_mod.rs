use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialController")]
cordl_type! {
    #[il2cpp("", "MaterialController", feature = "MaterialController")]
    class MaterialController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _material: __il::Gc<crate::UnityEngine::Material>,
            pub _renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Renderer>>>,
        }
        methods {
            ctor fn New();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
