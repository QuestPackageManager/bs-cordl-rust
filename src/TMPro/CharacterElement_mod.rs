use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+CharacterElement")]
cordl_type! {
    #[il2cpp("TMPro", "CharacterElement", feature = "TMPro+CharacterElement")]
    struct CharacterElement {
        fields {
            pub m_Unicode: u32,
            pub m_TextElement: __il::Gc<crate::TMPro::TMP_TextElement>,
        }
        methods {
            inst fn _ctor(textElement: __il::Gc<crate::TMPro::TMP_TextElement>) = ".ctor";
            inst fn get_Unicode() -> u32;
            inst fn set_Unicode(value: u32);
        }
    }
}
