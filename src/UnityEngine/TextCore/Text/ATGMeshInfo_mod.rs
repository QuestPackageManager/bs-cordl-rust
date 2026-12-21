use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+ATGMeshInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "ATGMeshInfo", feature = "UnityEngine+TextCore+Text+ATGMeshInfo")]
    struct ATGMeshInfo {
        fields {
            pub textElementInfos: __il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::NativeTextElementInfo>>,
            pub fontAssetId: i32,
            pub textElementCount: i32,
            pub fontAsset: __il::Gc<crate::UnityEngine::TextCore::Text::FontAsset>,
        }
    }
}
