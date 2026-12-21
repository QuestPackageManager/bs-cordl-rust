use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_TextElement_Legacy")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_TextElement_Legacy", feature = "TMPro+TMP_TextElement_Legacy")]
    class TMP_TextElement_Legacy: __il::Il2CppObject {
        fields {
            pub id: i32,
            pub x: f32,
            pub y: f32,
            pub width: f32,
            pub height: f32,
            pub xOffset: f32,
            pub yOffset: f32,
            pub xAdvance: f32,
            pub scale: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
