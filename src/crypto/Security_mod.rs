use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_crypto+Security")]
cordl_type! {
    #[il2cpp("crypto", "Security", feature = "crypto+Security")]
    class Security: __il::Il2CppObject {
        methods {
            static fn ComputeHash(text: __il::Gc<__il::Il2CppString>, salt: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn CreateCipher(isEncryption: bool, key: __il::Gc<__il::Il2CppString>, iv: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>;
            static fn Decrypt(cipherText: __il::Gc<__il::Il2CppString>, key: __il::Gc<__il::Il2CppString>, iv: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn Encrypt(plainText: __il::Gc<__il::Il2CppString>, key: __il::Gc<__il::Il2CppString>, iv: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GenerateText(_cordl_size: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
