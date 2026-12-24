use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+TripleDES")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "TripleDES", feature = "System+Security+Cryptography+TripleDES")]
    class TripleDES: crate::System::Security::Cryptography::SymmetricAlgorithm, contract = TripleDES_Methods {
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::TripleDES>;
            static fn EqualBytes(rgbKey: __il::Gc<__il::Il2CppArray<u8>>, start1: i32, start2: i32, count: i32) -> bool;
            static fn IsLegalKeySize(rgbKey: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn IsWeakKey(rgbKey: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_Key() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn set_Key(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
