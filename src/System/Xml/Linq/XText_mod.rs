use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XText")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XText", feature = "System+Xml+Linq+XText")]
    class XText: crate::System::Xml::Linq::XNode {
        fields {
            pub text: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(9) fn AppendText(sb: __il::Gc<crate::System::Text::StringBuilder>);
            virtual(10) fn CloneNode() -> __il::Gc<crate::System::Xml::Linq::XNode>;
            ctor fn New_Il2CppString0(value: __il::Gc<__il::Il2CppString>);
            ctor fn New_XText1(other: __il::Gc<crate::System::Xml::Linq::XText>);
            virtual(8) fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_XText1(other: __il::Gc<crate::System::Xml::Linq::XText>) = ".ctor";
            virtual(7) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
