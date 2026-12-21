use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlEntityReference")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlEntityReference", feature = "System+Xml+XmlEntityReference")]
    class XmlEntityReference: crate::System::Xml::XmlLinkedNode {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub lastChild: __il::Gc<crate::System::Xml::XmlLinkedNode>,
        }
        methods {
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn ConstructBaseURI(baseURI: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(28) fn IsValidChildType(_cordl_type: crate::System::Xml::XmlNodeType) -> bool;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(48) fn SetParent(node: __il::Gc<crate::System::Xml::XmlNode>);
            virtual(49) fn SetParentForLoad(node: __il::Gc<crate::System::Xml::XmlNode>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(43) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ChildBaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_IsContainer() -> bool;
            virtual(38) fn get_IsReadOnly() -> bool;
            virtual(20) fn get_LastNode() -> __il::Gc<crate::System::Xml::XmlLinkedNode>;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(8) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(21) fn set_LastNode(value: __il::Gc<crate::System::Xml::XmlLinkedNode>);
            virtual(9) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
