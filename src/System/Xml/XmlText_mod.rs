use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlText")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlText", feature = "System+Xml+XmlText")]
    class XmlText: crate::System::Xml::XmlCharacterData {
        methods {
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            ctor fn New_Il2CppString0(strData: __il::Gc<__il::Il2CppString>);
            ctor fn New_XmlDocument1(strData: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_Il2CppString0(strData: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_XmlDocument1(strData: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(58) fn get_IsText() -> bool;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(11) fn get_ParentNode() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(59) fn get_PreviousText() -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(8) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(56) fn get_XPNodeType() -> crate::System::Xml::XPath::XPathNodeType;
            virtual(9) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
