use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Internal+Cryptography+Helpers")]
cordl_type! {
    #[il2cpp("Internal.Cryptography", "Helpers", feature = "Internal+Cryptography+Helpers")]
    class Helpers: __il::Il2CppObject {
        methods {
            static fn CloneByteArray(src: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn NibbleToHex(b: u8) -> __il::Il2CppChar;
            static fn ToHexArrayUpper(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            static fn ToHexStringUpper(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
