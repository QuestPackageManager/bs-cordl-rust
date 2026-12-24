use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlCharacterData")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlCharacterData", feature = "System+Xml+XmlCharacterData")]
    class XmlCharacterData: crate::System::Xml::XmlLinkedNode, contract = XmlCharacterData_Methods {
        fields {
            pub data: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn CheckOnData(data: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn DecideXPNodeTypeForTextNodes(node: __il::Gc<crate::System::Xml::XmlNode>, xnt: __il::ByRefMut<crate::System::Xml::XPath::XPathNodeType>) -> bool;
            ctor fn New(data: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            inst fn _ctor(data: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(60) fn get_Data() -> __il::Gc<__il::Il2CppString>;
            virtual(39) fn get_InnerText() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(61) fn set_Data(value: __il::Gc<__il::Il2CppString>);
            virtual(40) fn set_InnerText(value: __il::Gc<__il::Il2CppString>);
            virtual(9) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
