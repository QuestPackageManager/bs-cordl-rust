use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+DHStandardGroups")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement", "DHStandardGroups", feature = "Org+BouncyCastle+Crypto+Agreement+DHStandardGroups")]
    class DHStandardGroups: __il::Il2CppObject {
        methods {
            static fn FromHex(hex: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn FromPG(hexP: __il::Gc<__il::Il2CppString>, hexG: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>;
            ctor fn New();
            static fn SafePrimeGen2_Il2CppString0(hexP: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters> = "SafePrimeGen2";
            static fn SafePrimeGen2_i32_1(hexP: __il::Gc<__il::Il2CppString>, l: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters> = "SafePrimeGen2";
            inst fn _ctor() = ".ctor";
        }
    }
}
