use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+Gcm+Tables1kGcmExponentiator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes.Gcm", "Tables1kGcmExponentiator", feature = "Org+BouncyCastle+Crypto+Modes+Gcm+Tables1kGcmExponentiator")]
    class Tables1kGcmExponentiator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::Gcm::IGcmExponentiator,
        }
        fields {
            pub lookupPowX2: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn EnsureAvailable(bit: i32);
            inst fn ExponentiateX(pow: i64, output: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Init(x: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
