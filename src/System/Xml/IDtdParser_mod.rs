use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IDtdParser")]
cordl_type! {
    #[il2cpp("System.Xml", "IDtdParser", feature = "System+Xml+IDtdParser")]
    interface IDtdParser, contract = IDtdParser_Methods {
        methods {
            virtual(1) fn ParseFreeFloatingDtd(baseUri: __il::Gc<__il::Il2CppString>, docTypeName: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, internalSubset: __il::Gc<__il::Il2CppString>, adapter: __il::Gc<crate::System::Xml::IDtdParserAdapter>) -> __il::Gc<crate::System::Xml::IDtdInfo>;
            virtual(0) fn ParseInternalDtd(adapter: __il::Gc<crate::System::Xml::IDtdParserAdapter>, saveInternalSubset: bool) -> __il::Gc<crate::System::Xml::IDtdInfo>;
        }
    }
}
