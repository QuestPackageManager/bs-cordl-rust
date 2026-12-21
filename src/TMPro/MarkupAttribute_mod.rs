use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+MarkupAttribute")]
cordl_type! {
    #[il2cpp("TMPro", "MarkupAttribute", feature = "TMPro+MarkupAttribute")]
    struct MarkupAttribute {
        fields {
            pub m_NameHashCode: i32,
            pub m_ValueHashCode: i32,
            pub m_ValueStartIndex: i32,
            pub m_ValueLength: i32,
        }
        methods {
            inst fn get_NameHashCode() -> i32;
            inst fn get_ValueHashCode() -> i32;
            inst fn get_ValueLength() -> i32;
            inst fn get_ValueStartIndex() -> i32;
            inst fn set_NameHashCode(value: i32);
            inst fn set_ValueHashCode(value: i32);
            inst fn set_ValueLength(value: i32);
            inst fn set_ValueStartIndex(value: i32);
        }
    }
}
