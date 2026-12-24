use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IRawAgreement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IRawAgreement", feature = "Org+BouncyCastle+Crypto+IRawAgreement")]
    interface IRawAgreement, contract = IRawAgreement_Methods {
        methods {
            virtual(2) fn CalculateAgreement(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32);
            virtual(0) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            virtual(1) fn get_AgreementSize() -> i32;
        }
    }
}
