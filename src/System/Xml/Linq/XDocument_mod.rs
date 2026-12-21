use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XDocument")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XDocument", feature = "System+Xml+Linq+XDocument")]
    class XDocument: crate::System::Xml::Linq::XContainer {
        fields {
            pub _declaration: __il::Gc<crate::System::Xml::Linq::XDeclaration>,
        }
        methods {
            virtual(11) fn AddAttribute(a: __il::Gc<crate::System::Xml::Linq::XAttribute>);
            virtual(12) fn AddAttributeSkipNotify(a: __il::Gc<crate::System::Xml::Linq::XAttribute>);
            virtual(10) fn CloneNode() -> __il::Gc<crate::System::Xml::Linq::XNode>;
            inst fn GetFirstNode<T>() -> T;
            static fn IsWhitespace(s: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_0();
            ctor fn New_XDocument1(other: __il::Gc<crate::System::Xml::Linq::XDocument>);
            inst fn ValidateDocument(previous: __il::Gc<crate::System::Xml::Linq::XNode>, allowBefore: crate::System::Xml::XmlNodeType, allowAfter: crate::System::Xml::XmlNodeType);
            virtual(13) fn ValidateNode(node: __il::Gc<crate::System::Xml::Linq::XNode>, previous: __il::Gc<crate::System::Xml::Linq::XNode>);
            virtual(14) fn ValidateString(s: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_XDocument1(other: __il::Gc<crate::System::Xml::Linq::XDocument>) = ".ctor";
            inst fn get_Declaration() -> __il::Gc<crate::System::Xml::Linq::XDeclaration>;
            virtual(7) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Root() -> __il::Gc<crate::System::Xml::Linq::XElement>;
            inst fn set_Declaration(value: __il::Gc<crate::System::Xml::Linq::XDeclaration>);
        }
    }
}
