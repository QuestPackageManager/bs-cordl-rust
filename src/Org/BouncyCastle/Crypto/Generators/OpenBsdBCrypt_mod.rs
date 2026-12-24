use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+OpenBsdBCrypt")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "OpenBsdBCrypt", feature = "Org+BouncyCastle+Crypto+Generators+OpenBsdBCrypt")]
    class OpenBsdBCrypt: __il::Il2CppObject {
        methods {
            static fn CheckPassword(bcryptString: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> bool;
            static fn CreateBcryptString(version: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<u8>>, salt: __il::Gc<__il::Il2CppArray<u8>>, cost: i32) -> __il::Gc<__il::Il2CppString>;
            static fn DecodeSaltString(saltString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn EncodeData(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn Generate_Il2CppArray_i32_0(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, cost: i32) -> __il::Gc<__il::Il2CppString> = "Generate";
            static fn Generate_Il2CppString_Il2CppArray_i32_1(version: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, salt: __il::Gc<__il::Il2CppArray<u8>>, cost: i32) -> __il::Gc<__il::Il2CppString> = "Generate";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
