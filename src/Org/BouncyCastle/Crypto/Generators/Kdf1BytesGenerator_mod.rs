use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+Kdf1BytesGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "Kdf1BytesGenerator", feature = "Org+BouncyCastle+Crypto+Generators+Kdf1BytesGenerator")]
    class Kdf1BytesGenerator: crate::Org::BouncyCastle::Crypto::Generators::BaseKdfBytesGenerator {
        methods {
            ctor fn New(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn _ctor(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
        }
    }
}
