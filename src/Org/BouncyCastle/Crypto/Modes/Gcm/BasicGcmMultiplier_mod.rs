use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+Gcm+BasicGcmMultiplier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes.Gcm", "BasicGcmMultiplier", feature = "Org+BouncyCastle+Crypto+Modes+Gcm+BasicGcmMultiplier")]
    class BasicGcmMultiplier: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::Gcm::IGcmMultiplier,
        }
        fields {
            pub H: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            inst fn Init(H: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn MultiplyH(x: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
