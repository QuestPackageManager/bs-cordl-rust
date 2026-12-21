use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+RichTextTagAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "RichTextTagAttribute", feature = "UnityEngine+TextCore+Text+RichTextTagAttribute")]
    struct RichTextTagAttribute {
        fields {
            pub nameHashCode: i32,
            pub valueHashCode: i32,
            pub valueType: crate::UnityEngine::TextCore::Text::TagValueType,
            pub valueStartIndex: i32,
            pub valueLength: i32,
            pub unitType: crate::UnityEngine::TextCore::Text::TagUnitType,
        }
    }
}
