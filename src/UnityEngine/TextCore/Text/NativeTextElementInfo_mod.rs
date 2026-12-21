use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+NativeTextElementInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "NativeTextElementInfo", feature = "UnityEngine+TextCore+Text+NativeTextElementInfo")]
    struct NativeTextElementInfo {
        fields {
            pub glyphID: i32,
            pub bottomLeft: crate::UnityEngine::TextCore::Text::TextCoreVertex,
            pub topLeft: crate::UnityEngine::TextCore::Text::TextCoreVertex,
            pub topRight: crate::UnityEngine::TextCore::Text::TextCoreVertex,
            pub bottomRight: crate::UnityEngine::TextCore::Text::TextCoreVertex,
        }
    }
}
