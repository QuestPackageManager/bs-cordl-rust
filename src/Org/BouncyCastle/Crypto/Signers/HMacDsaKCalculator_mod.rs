use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+HMacDsaKCalculator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "HMacDsaKCalculator", feature = "Org+BouncyCastle+Crypto+Signers+HMacDsaKCalculator")]
    class HMacDsaKCalculator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Signers::IDsaKCalculator,
        }
        fields {
            pub hMac: __il::Gc<crate::Org::BouncyCastle::Crypto::Macs::HMac>,
            pub K: __il::Gc<__il::Il2CppArray<u8>>,
            pub V: __il::Gc<__il::Il2CppArray<u8>>,
            pub n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            inst fn BitsToInt(t: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn Init_BigInteger_Il2CppArray1(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, message: __il::Gc<__il::Il2CppArray<u8>>) = "Init";
            virtual(9) fn Init_SecureRandom0(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "Init";
            ctor fn New(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            virtual(10) fn NextK() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            virtual(8) fn get_IsDeterministic() -> bool;
        }
    }
}
