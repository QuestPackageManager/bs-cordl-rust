use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MaterialUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "MaterialUtility", feature = "UnityEngine+ProBuilder+MaterialUtility")]
    class MaterialUtility: __il::Il2CppObject {
        methods {
            static fn GetMaterialCount(renderer: __il::Gc<crate::UnityEngine::Renderer>) -> i32;
            static fn GetSharedMaterial(renderer: __il::Gc<crate::UnityEngine::Renderer>, index: i32) -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
