use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+DsaParametersGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "DsaParametersGenerator", feature = "Org+BouncyCastle+Crypto+Generators+DsaParametersGenerator")]
    class DsaParametersGenerator: __il::Il2CppObject {
        fields {
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub L: i32,
            pub N: i32,
            pub certainty: i32,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub use186_3: bool,
            pub usageIndex: i32,
        }
        methods {
            virtual(8) fn CalculateGenerator_FIPS186_2(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(10) fn CalculateGenerator_FIPS186_3_Unverifiable(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(11) fn CalculateGenerator_FIPS186_3_Verifiable(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seed: __il::Gc<__il::Il2CppArray<u8>>, index: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn GenerateParameters() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>;
            virtual(7) fn GenerateParameters_FIPS186_2() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>;
            virtual(9) fn GenerateParameters_FIPS186_3() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameters>;
            static fn GetDefaultN(L: i32) -> i32;
            static fn Hash(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>);
            static fn Inc(buf: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(5) fn Init_DsaParameterGenerationParameters1(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DsaParameterGenerationParameters>) = "Init";
            virtual(4) fn Init_i32_i32_SecureRandom0(_cordl_size: i32, certainty: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "Init";
            static fn IsValidDsaStrength(strength: i32) -> bool;
            ctor fn New_0();
            ctor fn New_IDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDigest1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
        }
    }
}
