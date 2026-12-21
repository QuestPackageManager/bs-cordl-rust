use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlEntity")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlEntity", feature = "System+Xml+XmlEntity")]
    class XmlEntity: crate::System::Xml::XmlNode {
        fields {
            pub publicId: __il::Gc<__il::Il2CppString>,
            pub systemId: __il::Gc<__il::Il2CppString>,
            pub notationName: __il::Gc<__il::Il2CppString>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub unparsedReplacementStr: __il::Gc<__il::Il2CppString>,
            pub baseURI: __il::Gc<__il::Il2CppString>,
            pub lastChild: __il::Gc<crate::System::Xml::XmlLinkedNode>,
            pub childrenFoliating: bool,
        }
        methods {
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(28) fn IsValidChildType(_cordl_type: crate::System::Xml::XmlNodeType) -> bool;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, strdata: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, notationName: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            inst fn SetBaseURI(inBaseURI: __il::Gc<__il::Il2CppString>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, strdata: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, notationName: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(43) fn get_BaseURI() -> __il::Gc<__il::Il2CppString>;
            virtual(39) fn get_InnerText() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_IsContainer() -> bool;
            virtual(38) fn get_IsReadOnly() -> bool;
            virtual(20) fn get_LastNode() -> __il::Gc<crate::System::Xml::XmlLinkedNode>;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_SystemId() -> __il::Gc<__il::Il2CppString>;
            virtual(40) fn set_InnerText(value: __il::Gc<__il::Il2CppString>);
            virtual(41) fn set_InnerXml(value: __il::Gc<__il::Il2CppString>);
            virtual(21) fn set_LastNode(value: __il::Gc<crate::System::Xml::XmlLinkedNode>);
        }
    }
}
