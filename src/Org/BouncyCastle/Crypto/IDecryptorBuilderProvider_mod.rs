use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IDecryptorBuilderProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IDecryptorBuilderProvider", feature = "Org+BouncyCastle+Crypto+IDecryptorBuilderProvider")]
    interface IDecryptorBuilderProvider, contract = IDecryptorBuilderProvider_Methods {
        methods {
            virtual(0) fn CreateDecryptorBuilder(algorithmDetails: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherBuilder>;
        }
    }
}
