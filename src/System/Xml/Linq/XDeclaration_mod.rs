use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XDeclaration")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XDeclaration", feature = "System+Xml+Linq+XDeclaration")]
    class XDeclaration: __il::Il2CppObject {
        fields {
            pub _version: __il::Gc<__il::Il2CppString>,
            pub _encoding: __il::Gc<__il::Il2CppString>,
            pub _standalone: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_Il2CppString_Il2CppString_Il2CppString0(version: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<__il::Il2CppString>, standalone: __il::Gc<__il::Il2CppString>);
            ctor fn New_XDeclaration1(other: __il::Gc<crate::System::Xml::Linq::XDeclaration>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString0(version: __il::Gc<__il::Il2CppString>, encoding: __il::Gc<__il::Il2CppString>, standalone: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_XDeclaration1(other: __il::Gc<crate::System::Xml::Linq::XDeclaration>) = ".ctor";
            inst fn get_Encoding() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Standalone() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Version() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Encoding(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Standalone(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
