use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlUnspecifiedAttribute")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlUnspecifiedAttribute", feature = "System+Xml+XmlUnspecifiedAttribute")]
    class XmlUnspecifiedAttribute: crate::System::Xml::XmlAttribute {
        fields {
            pub fSpecified: bool,
        }
        methods {
            virtual(26) fn AppendChild(newChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(32) fn CloneNode(deep: bool) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(23) fn InsertAfter(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            virtual(22) fn InsertBefore(newChild: __il::Gc<crate::System::Xml::XmlNode>, refChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            ctor fn New(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>);
            virtual(24) fn RemoveChild(oldChild: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<crate::System::Xml::XmlNode>;
            inst fn SetSpecified(f: bool);
            virtual(44) fn WriteTo(w: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(prefix: __il::Gc<__il::Il2CppString>, localName: __il::Gc<__il::Il2CppString>, namespaceURI: __il::Gc<__il::Il2CppString>, doc: __il::Gc<crate::System::Xml::XmlDocument>) = ".ctor";
            virtual(60) fn get_Specified() -> bool;
            virtual(40) fn set_InnerText(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
