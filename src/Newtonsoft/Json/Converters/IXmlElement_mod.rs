use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+IXmlElement")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "IXmlElement", feature = "Newtonsoft+Json+Converters+IXmlElement")]
    interface IXmlElement, contract = IXmlElement_Methods {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        methods {
            virtual(1) fn GetPrefixOfNamespace(namespaceUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn SetAttributeNode(attribute: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>);
            virtual(2) fn get_IsEmpty() -> bool;
        }
    }
}
