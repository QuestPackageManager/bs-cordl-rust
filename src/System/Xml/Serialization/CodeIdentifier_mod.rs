use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+CodeIdentifier")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "CodeIdentifier", feature = "System+Xml+Serialization+CodeIdentifier")]
    class CodeIdentifier: __il::Il2CppObject {
        methods {
            static fn IsValid(c: __il::Il2CppChar) -> bool;
            static fn IsValidStart(c: __il::Il2CppChar) -> bool;
            static fn MakePascal(identifier: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn MakeValid(identifier: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
