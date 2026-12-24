use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlLinkedNode")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlLinkedNode", feature = "System+Xml+XmlLinkedNode")]
    class XmlLinkedNode: crate::System::Xml::XmlNode, contract = XmlLinkedNode_Methods {
        fields {
            pub next: __il::Gc<crate::System::Xml::XmlLinkedNode>,
        }
        methods {
            ctor fn New(doc: __il::Gc<crate::System::Xml::XmlDocument>);
            inst fn _ctor(doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(14) fn get_NextSibling() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(13) fn get_PreviousSibling() -> __il::Gc<crate::System::Xml::XmlNode>;
        }
    }
}
