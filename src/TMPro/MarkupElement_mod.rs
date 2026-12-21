use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+MarkupElement")]
cordl_type! {
    #[il2cpp("TMPro", "MarkupElement", feature = "TMPro+MarkupElement")]
    struct MarkupElement {
        fields {
            pub m_Attributes: __il::Gc<__il::Il2CppArray<crate::TMPro::MarkupAttribute>>,
        }
        methods {
            inst fn _ctor(nameHashCode: i32, startIndex: i32, length: i32) = ".ctor";
            inst fn get_Attributes() -> __il::Gc<__il::Il2CppArray<crate::TMPro::MarkupAttribute>>;
            inst fn get_NameHashCode() -> i32;
            inst fn get_ValueHashCode() -> i32;
            inst fn get_ValueLength() -> i32;
            inst fn get_ValueStartIndex() -> i32;
            inst fn set_Attributes(value: __il::Gc<__il::Il2CppArray<crate::TMPro::MarkupAttribute>>);
            inst fn set_NameHashCode(value: i32);
            inst fn set_ValueHashCode(value: i32);
            inst fn set_ValueLength(value: i32);
            inst fn set_ValueStartIndex(value: i32);
        }
    }
}
