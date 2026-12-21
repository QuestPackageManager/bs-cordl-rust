use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XProcessingInstruction")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XProcessingInstruction", feature = "System+Xml+Linq+XProcessingInstruction")]
    class XProcessingInstruction: crate::System::Xml::Linq::XNode {
        fields {
            pub target: __il::Gc<__il::Il2CppString>,
            pub data: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn CloneNode() -> __il::Gc<crate::System::Xml::Linq::XNode>;
            ctor fn New_Il2CppString_Il2CppString0(target: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>);
            ctor fn New_XProcessingInstruction1(other: __il::Gc<crate::System::Xml::Linq::XProcessingInstruction>);
            static fn ValidateName(name: __il::Gc<__il::Il2CppString>);
            virtual(8) fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor_Il2CppString_Il2CppString0(target: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_XProcessingInstruction1(other: __il::Gc<crate::System::Xml::Linq::XProcessingInstruction>) = ".ctor";
            inst fn get_Data() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_NodeType() -> crate::System::Xml::XmlNodeType;
            inst fn get_Target() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Data(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
