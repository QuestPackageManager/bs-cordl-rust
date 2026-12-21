use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XAttribute", feature = "System+Xml+Linq+XAttribute")]
    class XAttribute: crate::System::Xml::Linq::XObject {
        fields {
            pub next: __il::Gc<crate::System::Xml::Linq::XAttribute>,
            pub name: __il::Gc<crate::System::Xml::Linq::XName>,
            pub value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetPrefixOfNamespace(ns: __il::Gc<crate::System::Xml::Linq::XNamespace>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New_XAttribute1(other: __il::Gc<crate::System::Xml::Linq::XAttribute>);
            ctor fn New_XName_Il2CppObject0(name: __il::Gc<crate::System::Xml::Linq::XName>, value: __il::Gc<__il::Il2CppObject>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn ValidateAttribute(name: __il::Gc<crate::System::Xml::Linq::XName>, value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_XAttribute1(other: __il::Gc<crate::System::Xml::Linq::XAttribute>) = ".ctor";
            inst fn _ctor_XName_Il2CppObject0(name: __il::Gc<crate::System::Xml::Linq::XName>, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_IsNamespaceDeclaration() -> bool;
            inst fn get_Name() -> __il::Gc<crate::System::Xml::Linq::XName>;
            virtual(7) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
