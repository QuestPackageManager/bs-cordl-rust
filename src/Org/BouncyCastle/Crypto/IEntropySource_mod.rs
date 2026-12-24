use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IEntropySource")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IEntropySource", feature = "Org+BouncyCastle+Crypto+IEntropySource")]
    interface IEntropySource, contract = IEntropySource_Methods {
        methods {
            virtual(1) fn GetEntropy() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn get_EntropySize() -> i32;
            virtual(0) fn get_IsPredictionResistant() -> bool;
        }
    }
}
