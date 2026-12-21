use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+Mesh_Extents")]
cordl_type! {
    #[il2cpp("TMPro", "Mesh_Extents", feature = "TMPro+Mesh_Extents")]
    struct Mesh_Extents {
        fields {
            pub min: crate::UnityEngine::Vector2,
            pub max: crate::UnityEngine::Vector2,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(min: crate::UnityEngine::Vector2, max: crate::UnityEngine::Vector2) = ".ctor";
        }
    }
}
