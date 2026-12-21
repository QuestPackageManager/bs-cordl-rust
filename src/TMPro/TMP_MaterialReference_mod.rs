use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_MaterialReference")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_MaterialReference", feature = "TMPro+TMP_MaterialReference")]
    struct TMP_MaterialReference {
        fields {
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub referenceCount: i32,
        }
    }
}
