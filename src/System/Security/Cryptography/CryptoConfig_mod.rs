use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+CryptoConfig")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "CryptoConfig", feature = "System+Security+Cryptography+CryptoConfig")]
    class CryptoConfig: __il::Il2CppObject {
        methods {
            static fn CreateFromName_Il2CppArray1(name: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject> = "CreateFromName";
            static fn CreateFromName_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "CreateFromName";
            static fn EncodeLongNumber(x: i64) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn EncodeOID(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn MapNameToOID(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn get_AllowOnlyFipsAlgorithms() -> bool;
        }
    }
}
