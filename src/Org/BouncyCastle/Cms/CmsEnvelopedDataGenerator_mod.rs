use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsEnvelopedDataGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsEnvelopedDataGenerator", feature = "Org+BouncyCastle+Cms+CmsEnvelopedDataGenerator")]
    class CmsEnvelopedDataGenerator: crate::Org::BouncyCastle::Cms::CmsEnvelopedGenerator {
        methods {
            inst fn Generate_ICipherBuilderWithKey2(content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, cipherBuilder: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherBuilderWithKey>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsEnvelopedData> = "Generate";
            inst fn Generate_Il2CppString1(content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, encryptionOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsEnvelopedData> = "Generate";
            inst fn Generate_Il2CppString_CipherKeyGenerator0(content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, encryptionOid: __il::Gc<__il::Il2CppString>, keyGen: __il::Gc<crate::Org::BouncyCastle::Crypto::CipherKeyGenerator>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsEnvelopedData> = "Generate";
            inst fn Generate_Il2CppString_i32_3(content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, encryptionOid: __il::Gc<__il::Il2CppString>, keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsEnvelopedData> = "Generate";
            ctor fn New_0();
            ctor fn New_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SecureRandom1(_cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
