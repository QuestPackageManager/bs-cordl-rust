use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsAuthenticatedGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsAuthenticatedGenerator", feature = "Org+BouncyCastle+Cms+CmsAuthenticatedGenerator")]
    class CmsAuthenticatedGenerator: crate::Org::BouncyCastle::Cms::CmsEnvelopedGenerator {
        methods {
            ctor fn New_0();
            ctor fn New_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
