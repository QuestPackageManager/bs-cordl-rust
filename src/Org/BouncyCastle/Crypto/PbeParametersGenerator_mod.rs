use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+PbeParametersGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "PbeParametersGenerator", feature = "Org+BouncyCastle+Crypto+PbeParametersGenerator")]
    class PbeParametersGenerator: __il::Il2CppObject, contract = PbeParametersGenerator_Methods {
        fields {
            pub mPassword: __il::Gc<__il::Il2CppArray<u8>>,
            pub mSalt: __il::Gc<__il::Il2CppArray<u8>>,
            pub mIterationCount: i32,
        }
        methods {
            abstract(12) fn GenerateDerivedMacParameters(keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
            abstract(9) fn GenerateDerivedParameters_Il2CppString_i32_1(algorithm: __il::Gc<__il::Il2CppString>, keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            abstract(11) fn GenerateDerivedParameters_Il2CppString_i32_i32_3(algorithm: __il::Gc<__il::Il2CppString>, keySize: i32, ivSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            abstract(8) fn GenerateDerivedParameters_i32_0(keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            abstract(10) fn GenerateDerivedParameters_i32_i32_2(keySize: i32, ivSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            inst fn GetPassword() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetSalt() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn Init(password: __il::Gc<__il::Il2CppArray<u8>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32);
            ctor fn New();
            static fn Pkcs12PasswordToBytes_Il2CppArray0(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Pkcs12PasswordToBytes";
            static fn Pkcs12PasswordToBytes__cordl_bool1(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, wrongPkcs12Zero: bool) -> __il::Gc<__il::Il2CppArray<u8>> = "Pkcs12PasswordToBytes";
            static fn Pkcs5PasswordToBytes_Il2CppArray0(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Pkcs5PasswordToBytes";
            static fn Pkcs5PasswordToBytes_Il2CppString1(password: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "Pkcs5PasswordToBytes";
            static fn Pkcs5PasswordToUtf8Bytes_Il2CppArray0(password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Pkcs5PasswordToUtf8Bytes";
            static fn Pkcs5PasswordToUtf8Bytes_Il2CppString1(password: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "Pkcs5PasswordToUtf8Bytes";
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_IterationCount() -> i32;
            virtual(5) fn get_Password() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(6) fn get_Salt() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
