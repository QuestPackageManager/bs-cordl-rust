use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+CodePageDataItem")]
cordl_type! {
    #[il2cpp("System.Globalization", "CodePageDataItem", feature = "System+Globalization+CodePageDataItem")]
    class CodePageDataItem: __il::Il2CppObject {
        fields {
            pub m_dataIndex: i32,
            pub m_uiFamilyCodePage: i32,
            pub m_webName: __il::Gc<__il::Il2CppString>,
            pub m_flags: u32,
        }
        methods {
            static fn CreateString(pStrings: __il::Gc<__il::Il2CppString>, index: u32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(dataIndex: i32);
            inst fn _ctor(dataIndex: i32) = ".ctor";
            inst fn get_WebName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
