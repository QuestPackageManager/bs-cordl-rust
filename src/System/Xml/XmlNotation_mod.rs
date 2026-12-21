use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNotation")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNotation", feature = "System+Xml+XmlNotation")]
    class XmlNotation: crate::System::Xml::XmlNode {
        fields {
            pub publicId: __il::Gc<__il::Il2CppString>,
            pub systemId: __il::Gc<__il::Il2CppString>,
            pub name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(45) fn WriteContentTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, publicId: __il::Gc<__il::Il2CppString>, systemId: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(38) fn get_IsReadOnly() -> bool;
            virtual(37) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            virtual(41) fn set_InnerXml(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
