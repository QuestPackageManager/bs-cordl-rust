use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+Pkcs5S2ParametersGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "Pkcs5S2ParametersGenerator", feature = "Org+BouncyCastle+Crypto+Generators+Pkcs5S2ParametersGenerator")]
    class Pkcs5S2ParametersGenerator: crate::Org::BouncyCastle::Crypto::PbeParametersGenerator {
        fields {
            pub hMac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
            pub state: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn F(S: __il::Gc<__il::Il2CppArray<u8>>, c: i32, iBuf: __il::Gc<__il::Il2CppArray<u8>>, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32);
            inst fn GenerateDerivedKey(dkLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn GenerateDerivedMacParameters(keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
            virtual(9) fn GenerateDerivedParameters_Il2CppString_i32_1(algorithm: __il::Gc<__il::Il2CppString>, keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            virtual(11) fn GenerateDerivedParameters_Il2CppString_i32_i32_3(algorithm: __il::Gc<__il::Il2CppString>, keySize: i32, ivSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            virtual(8) fn GenerateDerivedParameters_i32_0(keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            virtual(10) fn GenerateDerivedParameters_i32_i32_2(keySize: i32, ivSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateDerivedParameters";
            ctor fn New_0();
            ctor fn New_IDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
        }
    }
}
