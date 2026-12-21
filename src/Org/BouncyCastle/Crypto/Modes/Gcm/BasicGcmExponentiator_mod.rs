use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+Gcm+BasicGcmExponentiator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes.Gcm", "BasicGcmExponentiator", feature = "Org+BouncyCastle+Crypto+Modes+Gcm+BasicGcmExponentiator")]
    class BasicGcmExponentiator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::Gcm::IGcmExponentiator,
        }
        fields {
            pub x: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            inst fn ExponentiateX(pow: i64, output: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Init(x: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
