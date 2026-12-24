use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+Gcm+IGcmExponentiator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes.Gcm", "IGcmExponentiator", feature = "Org+BouncyCastle+Crypto+Modes+Gcm+IGcmExponentiator")]
    interface IGcmExponentiator, contract = IGcmExponentiator_Methods {
        methods {
            virtual(1) fn ExponentiateX(pow: i64, output: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(0) fn Init(x: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
