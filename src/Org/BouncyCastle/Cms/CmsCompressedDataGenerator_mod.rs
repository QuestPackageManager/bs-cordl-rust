use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsCompressedDataGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsCompressedDataGenerator", feature = "Org+BouncyCastle+Cms+CmsCompressedDataGenerator")]
    class CmsCompressedDataGenerator: __il::Il2CppObject {
        consts {
            ZLib: &'static str = "1.2.840.113549.1.9.16.3.8";
        }
        methods {
            inst fn Generate(content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, compressionOid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsCompressedData>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
