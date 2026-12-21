use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+RichTextTagAttribute")]
cordl_type! {
    #[il2cpp("TMPro", "RichTextTagAttribute", feature = "TMPro+RichTextTagAttribute")]
    struct RichTextTagAttribute {
        fields {
            pub nameHashCode: i32,
            pub valueHashCode: i32,
            pub valueType: crate::TMPro::TagValueType,
            pub valueStartIndex: i32,
            pub valueLength: i32,
            pub unitType: crate::TMPro::TagUnitType,
        }
        methods {
            static fn get_Default() -> crate::TMPro::RichTextTagAttribute;
        }
    }
}
