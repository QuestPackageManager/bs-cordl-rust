use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Shaders")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Shaders", feature = "UnityEngine+UIElements+UIR+Shaders")]
    class Shaders: __il::Il2CppObject {
        methods {
            static fn Acquire();
            static fn GetOrCreateMaterial(material: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>, shaderName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Material>;
            static fn Release();
            static fn get_editorMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_runtimeMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_runtimeWorldMaterial() -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
