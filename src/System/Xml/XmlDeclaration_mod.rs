use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDeclaration")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDeclaration", feature = "System+Xml+XmlDeclaration")]
    class XmlDeclaration: crate::System::Xml::XmlLinkedNode {
        fields {
            pub version: __il::Gc<__il::Il2CppString>,
            pub encoding: __il::Gc<__il::Il2CppString>,
            pub standalone: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn IsValidXmlVersion(ver: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(version: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<__il::Il2CppString>, standalone: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(version: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<__il::Il2CppString>, standalone: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            inst fn get_Encoding() -> __il::Gc<__il::Il2CppString>;
            virtual(39) fn get_InnerText() -> __il::Gc<__il::Il2CppString>;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Standalone() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Encoding(value: __il::Gc<__il::Il2CppString>);
            virtual(40) fn set_InnerText(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Standalone(value: __il::Gc<__il::Il2CppString>);
            virtual(9) fn set_Value(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Version(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
