use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+BaseDigestCalculator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "BaseDigestCalculator", feature = "Org+BouncyCastle+Cms+BaseDigestCalculator")]
    class BaseDigestCalculator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Cms::IDigestCalculator,
        }
        fields {
            pub digest: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GetDigest() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(digest: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(digest: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
