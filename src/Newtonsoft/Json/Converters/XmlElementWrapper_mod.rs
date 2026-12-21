use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XmlElementWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XmlElementWrapper", feature = "Newtonsoft+Json+Converters+XmlElementWrapper")]
    class XmlElementWrapper: crate::Newtonsoft::Json::Converters::XmlNodeWrapper {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlElement,
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        fields {
            pub _element: __il::Gc<crate::System::Xml::XmlElement>,
        }
        methods {
            inst fn GetPrefixOfNamespace(namespaceUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(element: __il::Gc<crate::System::Xml::XmlElement>);
            inst fn SetAttributeNode(attribute: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>);
            inst fn _ctor(element: __il::Gc<crate::System::Xml::XmlElement>) = ".ctor";
            inst fn get_IsEmpty() -> bool;
        }
    }
}
