use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextStyle")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextStyle", feature = "UnityEngine+TextCore+Text+TextStyle")]
    class TextStyle: __il::Il2CppObject {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_HashCode: i32,
            pub m_OpeningDefinition: __il::Gc<__il::Il2CppString>,
            pub m_ClosingDefinition: __il::Gc<__il::Il2CppString>,
            pub m_OpeningTagArray: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_ClosingTagArray: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_OpeningTagUnicodeArray: __il::Gc<__il::Il2CppArray<u32>>,
            pub m_ClosingTagUnicodeArray: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            ctor fn New(styleName: __il::Gc<__il::Il2CppString>, styleOpeningDefinition: __il::Gc<__il::Il2CppString>, styleClosingDefinition: __il::Gc<__il::Il2CppString>);
            inst fn RefreshStyle();
            inst fn _ctor(styleName: __il::Gc<__il::Il2CppString>, styleOpeningDefinition: __il::Gc<__il::Il2CppString>, styleClosingDefinition: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_hashCode() -> i32;
            inst fn get_styleClosingDefinition() -> __il::Gc<__il::Il2CppString>;
            inst fn get_styleClosingTagArray() -> __il::Gc<__il::Il2CppArray<u32>>;
            inst fn get_styleOpeningDefinition() -> __il::Gc<__il::Il2CppString>;
            inst fn get_styleOpeningTagArray() -> __il::Gc<__il::Il2CppArray<u32>>;
        }
    }
}
