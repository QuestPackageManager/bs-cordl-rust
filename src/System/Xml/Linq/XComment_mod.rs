use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XComment")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XComment", feature = "System+Xml+Linq+XComment")]
    class XComment: crate::System::Xml::Linq::XNode {
        fields {
            pub value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn CloneNode() -> __il::Gc<crate::System::Xml::Linq::XNode>;
            ctor fn New_Il2CppString0(value: __il::Gc<__il::Il2CppString>);
            ctor fn New_XComment1(other: __il::Gc<crate::System::Xml::Linq::XComment>);
            virtual(8) fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_XComment1(other: __il::Gc<crate::System::Xml::Linq::XComment>) = ".ctor";
            virtual(7) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
