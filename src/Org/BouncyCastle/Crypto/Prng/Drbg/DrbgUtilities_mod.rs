use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+Drbg+DrbgUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng.Drbg", "DrbgUtilities", feature = "Org+BouncyCastle+Crypto+Prng+Drbg+DrbgUtilities")]
    class DrbgUtilities: __il::Il2CppObject {
        methods {
            static fn GetMaxSecurityStrength_IDigest0(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) -> i32 = "GetMaxSecurityStrength";
            static fn GetMaxSecurityStrength_IMac1(m: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>) -> i32 = "GetMaxSecurityStrength";
            static fn HashDF(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, seedMaterial: __il::Gc<__il::Il2CppArray<u8>>, seedLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn IsTooLarge(bytes: __il::Gc<__il::Il2CppArray<u8>>, maxBytes: i32) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
