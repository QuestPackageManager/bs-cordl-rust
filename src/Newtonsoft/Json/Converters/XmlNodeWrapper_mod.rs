use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XmlNodeWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XmlNodeWrapper", feature = "Newtonsoft+Json+Converters+XmlNodeWrapper")]
    class XmlNodeWrapper: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        fields {
            pub _node: __il::Gc<crate::System::Xml::XmlNode>,
            pub _childNodes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>,
            pub _attributes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>,
        }
        methods {
            inst fn AppendChild(newChild: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            ctor fn New(node: __il::Gc<crate::System::Xml::XmlNode>);
            static fn WrapNode(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn _ctor(node: __il::Gc<crate::System::Xml::XmlNode>) = ".ctor";
            inst fn get_Attributes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>;
            inst fn get_ChildNodes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>;
            inst fn get_HasAttributes() -> bool;
            virtual(15) fn get_HasChildNodes() -> bool;
            virtual(14) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NamespaceUri() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_ParentNode() -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn get_WrappedNode() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
