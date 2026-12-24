use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+Gcm+IGcmMultiplier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes.Gcm", "IGcmMultiplier", feature = "Org+BouncyCastle+Crypto+Modes+Gcm+IGcmMultiplier")]
    interface IGcmMultiplier, contract = IGcmMultiplier_Methods {
        methods {
            virtual(0) fn Init(H: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(1) fn MultiplyH(x: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
