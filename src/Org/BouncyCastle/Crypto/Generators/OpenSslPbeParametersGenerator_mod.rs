use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+OpenSslPbeParametersGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "OpenSslPbeParametersGenerator", feature = "Org+BouncyCastle+Crypto+Generators+OpenSslPbeParametersGenerator")]
    class OpenSslPbeParametersGenerator: crate::Org::BouncyCastle::Crypto::PbeParametersGenerator {
        fields {
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
        }
        methods {
            inst fn GenerateDerivedKey(bytesNeeded: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn GenerateDerivedMacParameters(keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
            virtual(9) fn GenerateDerivedParameters_Il2CppString_i32_1(algorithm: __il::Gc<__il::Il2CppString>, keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            virtual(11) fn GenerateDerivedParameters_Il2CppString_i32_i32_3(algorithm: __il::Gc<__il::Il2CppString>, keySize: i32, ivSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            virtual(8) fn GenerateDerivedParameters_i32_0(keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            virtual(10) fn GenerateDerivedParameters_i32_i32_2(keySize: i32, ivSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            virtual(13) fn Init_Il2CppArray_Il2CppArray1(password: __il::Gc<__il::Il2CppArray<u8>>, salt: __il::Gc<__il::Il2CppArray<u8>>) = "Init";
            virtual(4) fn Init_i32_0(password: __il::Gc<__il::Il2CppArray<u8>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) = "Init";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
