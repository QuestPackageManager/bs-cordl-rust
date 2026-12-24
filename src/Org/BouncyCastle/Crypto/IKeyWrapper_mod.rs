use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IKeyWrapper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IKeyWrapper", feature = "Org+BouncyCastle+Crypto+IKeyWrapper")]
    interface IKeyWrapper, contract = IKeyWrapper_Methods {
        methods {
            virtual(1) fn Wrap(keyData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockResult>;
            virtual(0) fn get_AlgorithmDetails() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
