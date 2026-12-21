use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+AesTransform")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "AesTransform", feature = "System+Security+Cryptography+AesTransform")]
    class AesTransform: crate::Mono::Security::Cryptography::SymmetricTransform {
        fields {
            pub expandedKey: __il::Gc<__il::Il2CppArray<u32>>,
            pub Nk: i32,
            pub Nr: i32,
        }
        methods {
            inst fn Decrypt128(indata: __il::Gc<__il::Il2CppArray<u8>>, outdata: __il::Gc<__il::Il2CppArray<u8>>, ekey: __il::Gc<__il::Il2CppArray<u32>>);
            virtual(15) fn ECB(input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Encrypt128(indata: __il::Gc<__il::Il2CppArray<u8>>, outdata: __il::Gc<__il::Il2CppArray<u8>>, ekey: __il::Gc<__il::Il2CppArray<u32>>);
            ctor fn New(algo: __il::Gc<crate::System::Security::Cryptography::Aes>, encryption: bool, key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn SubByte(a: u32) -> u32;
            inst fn _ctor(algo: __il::Gc<crate::System::Security::Cryptography::Aes>, encryption: bool, key: __il::Gc<__il::Il2CppArray<u8>>, iv: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
