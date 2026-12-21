use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlDataNode")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlDataNode", feature = "System+Runtime+Serialization+XmlDataNode")]
    class XmlDataNode: crate::System::Runtime::Serialization::DataNode_1<__il::Gc<__il::Il2CppObject>> {
        fields {
            pub xmlAttributes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::XmlAttribute>>>,
            pub xmlChildNodes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::XmlNode>>>,
            pub ownerDocument: __il::Gc<crate::System::Xml::XmlDocument>,
        }
        methods {
            virtual(23) fn Clear();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_OwnerDocument() -> __il::Gc<crate::System::Xml::XmlDocument>;
            inst fn get_XmlAttributes() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::XmlAttribute>>>;
            inst fn get_XmlChildNodes() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::XmlNode>>>;
            inst fn set_OwnerDocument(value: __il::Gc<crate::System::Xml::XmlDocument>);
            inst fn set_XmlAttributes(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::XmlAttribute>>>);
            inst fn set_XmlChildNodes(value: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Xml::XmlNode>>>);
        }
    }
}
