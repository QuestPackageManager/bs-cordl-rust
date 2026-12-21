use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DigestInputBuffer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DigestInputBuffer", feature = "Org+BouncyCastle+Crypto+Tls+DigestInputBuffer")]
    class DigestInputBuffer: crate::System::IO::MemoryStream {
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+DigestInputBuffer+DigStream")]
            pub DigStream = crate::Org::BouncyCastle::Crypto::Tls::DigestInputBuffer_DigStream;
        }
        methods {
            ctor fn New();
            inst fn UpdateDigest(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DigestInputBuffer+DigStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DigestInputBuffer/DigStream", feature = "Org+BouncyCastle+Crypto+Tls+DigestInputBuffer+DigStream")]
    class DigestInputBuffer_DigStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
        }
        methods {
            ctor fn New(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            virtual(38) fn Write(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
        }
    }
}
