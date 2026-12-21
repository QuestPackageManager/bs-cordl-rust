use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Xml+SmallXmlParserException")]
cordl_type! {
    #[il2cpp("Mono.Xml", "SmallXmlParserException", feature = "Mono+Xml+SmallXmlParserException")]
    class SmallXmlParserException: crate::System::SystemException, fields_at = 0x8c {
        fields {
            pub line: i32,
            pub column: i32,
        }
        methods {
            ctor fn New(msg: __il::Gc<__il::Il2CppString>, line: i32, column: i32);
            inst fn _ctor(msg: __il::Gc<__il::Il2CppString>, line: i32, column: i32) = ".ctor";
        }
    }
}
