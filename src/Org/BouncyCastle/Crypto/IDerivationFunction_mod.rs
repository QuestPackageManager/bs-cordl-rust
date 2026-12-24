use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IDerivationFunction")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IDerivationFunction", feature = "Org+BouncyCastle+Crypto+IDerivationFunction")]
    interface IDerivationFunction, contract = IDerivationFunction_Methods {
        methods {
            virtual(2) fn GenerateBytes(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, length: i32) -> i32;
            virtual(0) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationParameters>);
            virtual(1) fn get_Digest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
        }
    }
}
