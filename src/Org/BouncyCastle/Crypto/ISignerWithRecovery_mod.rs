use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+ISignerWithRecovery")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "ISignerWithRecovery", feature = "Org+BouncyCastle+Crypto+ISignerWithRecovery")]
    interface ISignerWithRecovery, contract = ISignerWithRecovery_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::ISigner,
        }
        methods {
            virtual(1) fn GetRecoveredMessage() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(0) fn HasFullMessage() -> bool;
            virtual(2) fn UpdateWithRecoveredMessage(signature: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
