use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+Extents")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "Extents", feature = "UnityEngine+TextCore+Text+Extents")]
    struct Extents {
        fields {
            pub min: crate::UnityEngine::Vector2,
            pub max: crate::UnityEngine::Vector2,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
