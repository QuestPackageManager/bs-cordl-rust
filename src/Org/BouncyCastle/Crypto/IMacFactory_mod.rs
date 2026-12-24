use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IMacFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IMacFactory", feature = "Org+BouncyCastle+Crypto+IMacFactory")]
    interface IMacFactory, contract = IMacFactory_Methods {
        methods {
            virtual(1) fn CreateCalculator() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCalculator>;
            virtual(0) fn get_AlgorithmDetails() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
