use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+IXmlNode")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "IXmlNode", feature = "Newtonsoft+Json+Converters+IXmlNode")]
    interface IXmlNode, contract = IXmlNode_Methods {
        methods {
            virtual(7) fn AppendChild(newChild: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(3) fn get_Attributes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>;
            virtual(2) fn get_ChildNodes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>;
            virtual(1) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_NamespaceUri() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(4) fn get_ParentNode() -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(5) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn get_WrappedNode() -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
