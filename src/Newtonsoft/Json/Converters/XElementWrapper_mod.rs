use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XElementWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XElementWrapper", feature = "Newtonsoft+Json+Converters+XElementWrapper")]
    class XElementWrapper: crate::Newtonsoft::Json::Converters::XContainerWrapper {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlElement,
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        fields {
            pub _attributes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>,
        }
        methods {
            virtual(21) fn AppendChild(newChild: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn GetPrefixOfNamespace(namespaceUri: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn HasImplicitNamespaceAttribute(namespaceUri: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(element: __il::Gc<crate::System::Xml::Linq::XElement>);
            inst fn SetAttributeNode(attribute: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>);
            inst fn _ctor(element: __il::Gc<crate::System::Xml::Linq::XElement>) = ".ctor";
            virtual(17) fn get_Attributes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>;
            inst fn get_Element() -> __il::Gc<crate::System::Xml::Linq::XElement>;
            inst fn get_IsEmpty() -> bool;
            virtual(15) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(22) fn get_NamespaceUri() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
