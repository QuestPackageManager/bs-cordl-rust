use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XmlDocumentTypeWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XmlDocumentTypeWrapper", feature = "Newtonsoft+Json+Converters+XmlDocumentTypeWrapper")]
    class XmlDocumentTypeWrapper: crate::Newtonsoft::Json::Converters::XmlNodeWrapper {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlDocumentType,
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        fields {
            pub _documentType: __il::Gc<crate::System::Xml::XmlDocumentType>,
        }
        methods {
            ctor fn New(documentType: __il::Gc<crate::System::Xml::XmlDocumentType>);
            inst fn _ctor(documentType: __il::Gc<crate::System::Xml::XmlDocumentType>) = ".ctor";
            inst fn get_InternalSubset() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Public() -> __il::Gc<__il::Il2CppString>;
            inst fn get_System() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
