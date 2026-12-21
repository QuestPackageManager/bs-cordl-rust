use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+Gcm+Tables64kGcmMultiplier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes.Gcm", "Tables64kGcmMultiplier", feature = "Org+BouncyCastle+Crypto+Modes+Gcm+Tables64kGcmMultiplier")]
    class Tables64kGcmMultiplier: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::Gcm::IGcmMultiplier,
        }
        fields {
            pub H: __il::Gc<__il::Il2CppArray<u8>>,
            pub M: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u32>>>>>>,
        }
        methods {
            inst fn Init(H: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn MultiplyH(x: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
