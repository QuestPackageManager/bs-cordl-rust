use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Style")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Style", feature = "TMPro+TMP_Style")]
    class TMP_Style: __il::Il2CppObject {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_HashCode: i32,
            pub m_OpeningDefinition: __il::Gc<__il::Il2CppString>,
            pub m_ClosingDefinition: __il::Gc<__il::Il2CppString>,
            pub m_OpeningTagArray: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_ClosingTagArray: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            ctor fn New(styleName: __il::Gc<__il::Il2CppString>, styleOpeningDefinition: __il::Gc<__il::Il2CppString>, styleClosingDefinition: __il::Gc<__il::Il2CppString>);
            inst fn RefreshStyle();
            inst fn _ctor(styleName: __il::Gc<__il::Il2CppString>, styleOpeningDefinition: __il::Gc<__il::Il2CppString>, styleClosingDefinition: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn get_NormalStyle() -> __il::Gc<crate::TMPro::TMP_Style>;
            inst fn get_hashCode() -> i32;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_styleClosingDefinition() -> __il::Gc<__il::Il2CppString>;
            inst fn get_styleClosingTagArray() -> __il::Gc<__il::Il2CppArray<u32>>;
            inst fn get_styleOpeningDefinition() -> __il::Gc<__il::Il2CppString>;
            inst fn get_styleOpeningTagArray() -> __il::Gc<__il::Il2CppArray<u32>>;
            inst fn set_hashCode(value: i32);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
