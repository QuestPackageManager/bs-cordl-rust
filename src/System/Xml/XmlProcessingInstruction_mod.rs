use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlProcessingInstruction")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlProcessingInstruction", feature = "System+Xml+XmlProcessingInstruction")]
    class XmlProcessingInstruction: crate::System::Xml::XmlLinkedNode {
        fields {
            pub target: __il::Gc<__il::Il2CppString>,
            pub data: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            ctor fn New(target: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(target: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(39) fn get_InnerText() -> __il::Gc<__il::Il2CppString>;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(8) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(57) fn get_XPLocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(56) fn get_XPNodeType() -> crate::System::Xml::XPath::XPathNodeType;
            inst fn set_Data(value: __il::Gc<__il::Il2CppString>);
            virtual(40) fn set_InnerText(value: __il::Gc<__il::Il2CppString>);
            virtual(9) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
