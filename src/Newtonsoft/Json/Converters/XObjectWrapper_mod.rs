use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XObjectWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XObjectWrapper", feature = "Newtonsoft+Json+Converters+XObjectWrapper")]
    class XObjectWrapper: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Converters::IXmlNode,
        }
        fields {
            pub _xmlObject: __il::Gc<crate::System::Xml::Linq::XObject>,
        }
        methods {
            virtual(21) fn AppendChild(newChild: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            ctor fn New(xmlObject: __il::Gc<crate::System::Xml::Linq::XObject>);
            inst fn _ctor(xmlObject: __il::Gc<crate::System::Xml::Linq::XObject>) = ".ctor";
            virtual(17) fn get_Attributes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>;
            virtual(16) fn get_ChildNodes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>;
            virtual(15) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(22) fn get_NamespaceUri() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(18) fn get_ParentNode() -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(19) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn get_WrappedNode() -> __il::Gc<__il::Il2CppObject>;
            virtual(20) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
