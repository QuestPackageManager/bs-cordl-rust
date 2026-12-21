use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextProcessingElement")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextProcessingElement", feature = "UnityEngine+TextCore+Text+TextProcessingElement")]
    struct TextProcessingElement {
        fields {
            pub elementType: crate::UnityEngine::TextCore::Text::TextProcessingElementType,
            pub unicode: u32,
            pub stringIndex: i32,
            pub length: i32,
        }
    }
}
