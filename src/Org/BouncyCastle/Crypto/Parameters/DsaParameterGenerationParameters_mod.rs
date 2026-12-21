use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+DsaParameterGenerationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "DsaParameterGenerationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+DsaParameterGenerationParameters")]
    class DsaParameterGenerationParameters: __il::Il2CppObject {
        fields {
            pub l: i32,
            pub n: i32,
            pub certainty: i32,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub usageIndex: i32,
        }
        consts {
            DigitalSignatureUsage: i32 = 1i32;
            KeyEstablishmentUsage: i32 = 2i32;
        }
        methods {
            ctor fn New_i32_1(L: i32, N: i32, certainty: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, usageIndex: i32);
            ctor fn New_i32_i32_i32_SecureRandom0(L: i32, N: i32, certainty: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_i32_1(L: i32, N: i32, certainty: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, usageIndex: i32) = ".ctor";
            inst fn _ctor_i32_i32_i32_SecureRandom0(L: i32, N: i32, certainty: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            virtual(7) fn get_Certainty() -> i32;
            virtual(4) fn get_L() -> i32;
            virtual(5) fn get_N() -> i32;
            virtual(8) fn get_Random() -> __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>;
            virtual(6) fn get_UsageIndex() -> i32;
        }
    }
}
