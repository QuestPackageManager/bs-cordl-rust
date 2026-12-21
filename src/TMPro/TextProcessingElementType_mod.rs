use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TextProcessingElementType")]
cordl_type! {
    #[il2cpp("TMPro", "TextProcessingElementType")]
    enum TextProcessingElementType: i32 {
        TextCharacterElement = 1i32,
        TextMarkupElement = 2i32,
        Undefined = 0i32,
    }
}
