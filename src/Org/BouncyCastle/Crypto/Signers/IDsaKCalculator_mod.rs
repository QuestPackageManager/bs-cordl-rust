use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+IDsaKCalculator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "IDsaKCalculator", feature = "Org+BouncyCastle+Crypto+Signers+IDsaKCalculator")]
    interface IDsaKCalculator, contract = IDsaKCalculator_Methods {
        methods {
            virtual(2) fn Init_BigInteger_Il2CppArray1(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, message: __il::Gc<__il::Il2CppArray<u8>>) = "Init";
            virtual(1) fn Init_SecureRandom0(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "Init";
            virtual(3) fn NextK() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(0) fn get_IsDeterministic() -> bool;
        }
    }
}
