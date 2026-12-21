use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextGenerationError")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextGenerationError")]
    enum TextGenerationError: i32 {
        CustomSizeOnNonDynamicFont = 1i32,
        CustomStyleOnNonDynamicFont = 2i32,
        NoFont = 4i32,
        None = 0i32,
    }
}
