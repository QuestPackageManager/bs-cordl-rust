use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XDocumentTypeWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XDocumentTypeWrapper", feature = "Newtonsoft+Json+Converters+XDocumentTypeWrapper")]
    class XDocumentTypeWrapper: crate::Newtonsoft::Json::Converters::XObjectWrapper {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlDocumentType,
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        fields {
            pub _documentType: __il::Gc<crate::System::Xml::Linq::XDocumentType>,
        }
        methods {
            ctor fn New(documentType: __il::Gc<crate::System::Xml::Linq::XDocumentType>);
            inst fn _ctor(documentType: __il::Gc<crate::System::Xml::Linq::XDocumentType>) = ".ctor";
            inst fn get_InternalSubset() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Public() -> __il::Gc<__il::Il2CppString>;
            inst fn get_System() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
