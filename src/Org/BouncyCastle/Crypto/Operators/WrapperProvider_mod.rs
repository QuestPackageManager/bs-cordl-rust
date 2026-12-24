use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+WrapperProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "WrapperProvider", feature = "Org+BouncyCastle+Crypto+Operators+WrapperProvider")]
    interface WrapperProvider, contract = WrapperProvider_Methods {
        methods {
            virtual(0) fn CreateWrapper(forWrapping: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
