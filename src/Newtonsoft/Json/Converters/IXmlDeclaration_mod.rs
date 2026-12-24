use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+IXmlDeclaration")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "IXmlDeclaration", feature = "Newtonsoft+Json+Converters+IXmlDeclaration")]
    interface IXmlDeclaration, contract = IXmlDeclaration_Methods {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        methods {
            virtual(1) fn get_Encoding() -> __il::Gc<__il::Il2CppString>;
            virtual(3) fn get_Standalone() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn get_Version() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn set_Encoding(value: __il::Gc<__il::Il2CppString>);
            virtual(4) fn set_Standalone(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
