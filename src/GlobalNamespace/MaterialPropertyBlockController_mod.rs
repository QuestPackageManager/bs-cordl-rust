use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaterialPropertyBlockController")]
cordl_type! {
    #[il2cpp("", "MaterialPropertyBlockController", feature = "MaterialPropertyBlockController")]
    class MaterialPropertyBlockController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Renderer>>>,
            pub _materialPropertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        }
        methods {
            inst fn ApplyChanges();
            ctor fn New();
            inst fn SetRendererState(newState: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_materialPropertyBlock() -> __il::Gc<crate::UnityEngine::MaterialPropertyBlock>;
            inst fn get_renderers() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Renderer>>>;
        }
    }
}
