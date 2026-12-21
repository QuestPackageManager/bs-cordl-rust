use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Glyph")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Glyph", feature = "TMPro+TMP_Glyph")]
    class TMP_Glyph: crate::TMPro::TMP_TextElement_Legacy {
        methods {
            static fn Clone(source: __il::Gc<crate::TMPro::TMP_Glyph>) -> __il::Gc<crate::TMPro::TMP_Glyph>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
