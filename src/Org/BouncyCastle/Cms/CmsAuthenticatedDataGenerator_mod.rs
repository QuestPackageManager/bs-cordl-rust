use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsAuthenticatedDataGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsAuthenticatedDataGenerator", feature = "Org+BouncyCastle+Cms+CmsAuthenticatedDataGenerator")]
    class CmsAuthenticatedDataGenerator: crate::Org::BouncyCastle::Cms::CmsAuthenticatedGenerator {
        methods {
            inst fn Generate_CipherKeyGenerator0(content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, macOid: __il::Gc<__il::Il2CppString>, keyGen: __il::Gc<crate::Org::BouncyCastle::Crypto::CipherKeyGenerator>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsAuthenticatedData> = "Generate";
            inst fn Generate_CmsProcessable_Il2CppString1(content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, encryptionOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsAuthenticatedData> = "Generate";
            ctor fn New_0();
            ctor fn New_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
