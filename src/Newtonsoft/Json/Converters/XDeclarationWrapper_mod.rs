use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XDeclarationWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XDeclarationWrapper", feature = "Newtonsoft+Json+Converters+XDeclarationWrapper")]
    class XDeclarationWrapper: crate::Newtonsoft::Json::Converters::XObjectWrapper {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlDeclaration,
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        fields {
            pub _Declaration_k__BackingField: __il::Gc<crate::System::Xml::Linq::XDeclaration>,
        }
        methods {
            ctor fn New(declaration: __il::Gc<crate::System::Xml::Linq::XDeclaration>);
            inst fn _ctor(declaration: __il::Gc<crate::System::Xml::Linq::XDeclaration>) = ".ctor";
            inst fn get_Declaration() -> __il::Gc<crate::System::Xml::Linq::XDeclaration>;
            inst fn get_Encoding() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Standalone() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Encoding(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Standalone(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
