use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+ATGMeshInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "ATGMeshInfo", feature = "UnityEngine+TextCore+Text+ATGMeshInfo")]
    struct ATGMeshInfo {
        fields {
            pub m_TextElementInfosPtr: crate::System::IntPtr,
            pub m_TextElementCount: i32,
            pub textAssetId: i32,
        }
        methods {
            inst fn get_textElementInfos() -> crate::System::Span_1<crate::UnityEngine::TextCore::Text::NativeTextElementInfo>;
        }
    }
}
