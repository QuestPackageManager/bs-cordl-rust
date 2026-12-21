use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+TernaryTreeReadOnly")]
cordl_type! {
    #[il2cpp("System.Xml", "TernaryTreeReadOnly", feature = "System+Xml+TernaryTreeReadOnly")]
    class TernaryTreeReadOnly: __il::Il2CppObject {
        fields {
            pub nodeBuffer: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn FindCaseInsensitiveString(stringToFind: __il::Gc<__il::Il2CppString>) -> u8;
            ctor fn New(nodeBuffer: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(nodeBuffer: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
