use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LOD")]
cordl_type! {
    #[il2cpp("UnityEngine", "LOD", feature = "UnityEngine+LOD")]
    struct LOD {
        fields {
            pub screenRelativeTransitionHeight: f32,
            pub fadeTransitionWidth: f32,
            pub renderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Renderer>>>,
        }
    }
}
