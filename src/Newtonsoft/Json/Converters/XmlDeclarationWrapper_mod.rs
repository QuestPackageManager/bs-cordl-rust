use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XmlDeclarationWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XmlDeclarationWrapper", feature = "Newtonsoft+Json+Converters+XmlDeclarationWrapper")]
    class XmlDeclarationWrapper: crate::Newtonsoft::Json::Converters::XmlNodeWrapper {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlDeclaration,
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        fields {
            pub _declaration: __il::Gc<crate::System::Xml::XmlDeclaration>,
        }
        methods {
            ctor fn New(declaration: __il::Gc<crate::System::Xml::XmlDeclaration>);
            inst fn _ctor(declaration: __il::Gc<crate::System::Xml::XmlDeclaration>) = ".ctor";
            inst fn get_Encoding() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Standalone() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Encoding(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Standalone(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
