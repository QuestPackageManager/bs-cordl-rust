use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+Extents")]
cordl_type! {
    #[il2cpp("TMPro", "Extents", feature = "TMPro+Extents")]
    struct Extents {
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
