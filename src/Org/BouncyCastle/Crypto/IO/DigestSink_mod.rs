use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IO+DigestSink")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.IO", "DigestSink", feature = "Org+BouncyCastle+Crypto+IO+DigestSink")]
    class DigestSink: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub mDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
        }
        methods {
            ctor fn New(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            virtual(38) fn Write(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            virtual(43) fn get_Digest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
        }
    }
}
