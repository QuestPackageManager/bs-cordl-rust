use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlComment")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlComment", feature = "System+Xml+XmlComment")]
    class XmlComment: crate::System::Xml::XmlCharacterData {
        methods {
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            ctor fn New(comment: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(comment: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(56) fn get_XPNodeType() -> crate::System::Xml::XPath::XPathNodeType;
        }
    }
}
