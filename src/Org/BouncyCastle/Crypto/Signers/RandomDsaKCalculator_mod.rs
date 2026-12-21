use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+RandomDsaKCalculator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "RandomDsaKCalculator", feature = "Org+BouncyCastle+Crypto+Signers+RandomDsaKCalculator")]
    class RandomDsaKCalculator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Signers::IDsaKCalculator,
        }
        fields {
            pub q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            virtual(10) fn Init_BigInteger_Il2CppArray1(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, message: __il::Gc<__il::Il2CppArray<u8>>) = "Init";
            virtual(9) fn Init_SecureRandom0(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "Init";
            ctor fn New();
            virtual(11) fn NextK() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_IsDeterministic() -> bool;
        }
    }
}
