use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlValidatingReader")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlValidatingReader", feature = "System+Xml+XmlValidatingReader")]
    class XmlValidatingReader: crate::System::Xml::XmlReader {
        fields {
            pub _cordl_impl: __il::Gc<crate::System::Xml::XmlValidatingReaderImpl>,
        }
        methods {
            virtual(40) fn GetAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(41) fn GetAttribute_Il2CppString_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(42) fn GetAttribute_i32_2(i: i32) -> __il::Gc<__il::Il2CppString> = "GetAttribute";
            virtual(56) fn LookupNamespace(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(43) fn MoveToAttribute_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(44) fn MoveToAttribute_Il2CppString1(localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>) -> bool = "MoveToAttribute";
            virtual(48) fn MoveToElement() -> bool;
            virtual(46) fn MoveToFirstAttribute() -> bool;
            virtual(47) fn MoveToNextAttribute() -> bool;
            virtual(50) fn Read() -> bool;
            virtual(49) fn ReadAttributeValue() -> bool;
            virtual(58) fn ResolveEntity();
            virtual(39) fn get_AttributeCount() -> i32;
            virtual(13) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_Depth() -> i32;
            virtual(51) fn get_EOF() -> bool;
            virtual(14) fn get_IsEmptyElement() -> bool;
            virtual(8) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(55) fn get_NameTable() -> __il::Gc<crate::System::Xml::XmlNameTable>;
            virtual(9) fn get_NamespaceURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespaces() -> bool;
            virtual(6) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(10) fn get_Prefix() -> __il::Gc<__il::Il2CppString>;
            virtual(53) fn get_ReadState() -> crate::System::Xml::ReadState;
            virtual(11) fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
