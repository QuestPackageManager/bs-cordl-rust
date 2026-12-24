use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IBasicAgreement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IBasicAgreement", feature = "Org+BouncyCastle+Crypto+IBasicAgreement")]
    interface IBasicAgreement, contract = IBasicAgreement_Methods {
        methods {
            virtual(2) fn CalculateAgreement(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(1) fn GetFieldSize() -> i32;
            virtual(0) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
        }
    }
}
