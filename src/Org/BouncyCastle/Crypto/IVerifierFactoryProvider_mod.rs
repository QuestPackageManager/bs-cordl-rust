use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IVerifierFactoryProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IVerifierFactoryProvider", feature = "Org+BouncyCastle+Crypto+IVerifierFactoryProvider")]
    interface IVerifierFactoryProvider, contract = IVerifierFactoryProvider_Methods {
        methods {
            virtual(0) fn CreateVerifierFactory(algorithmDetails: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactory>;
        }
    }
}
