use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+IDigestCalculator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "IDigestCalculator", feature = "Org+BouncyCastle+Cms+IDigestCalculator")]
    interface IDigestCalculator, contract = IDigestCalculator_Methods {
        methods {
            virtual(0) fn GetDigest() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
