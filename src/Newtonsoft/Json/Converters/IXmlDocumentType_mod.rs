use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+IXmlDocumentType")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "IXmlDocumentType", feature = "Newtonsoft+Json+Converters+IXmlDocumentType")]
    interface IXmlDocumentType, contract = IXmlDocumentType_Methods {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        methods {
            virtual(3) fn get_InternalSubset() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn get_Public() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_System() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
