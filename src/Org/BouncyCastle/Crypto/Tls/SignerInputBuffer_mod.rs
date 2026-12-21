use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SignerInputBuffer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SignerInputBuffer", feature = "Org+BouncyCastle+Crypto+Tls+SignerInputBuffer")]
    class SignerInputBuffer: crate::System::IO::MemoryStream {
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+SignerInputBuffer+SigStream")]
            pub SigStream = crate::Org::BouncyCastle::Crypto::Tls::SignerInputBuffer_SigStream;
        }
        methods {
            ctor fn New();
            inst fn UpdateSigner(s: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SignerInputBuffer+SigStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SignerInputBuffer/SigStream", feature = "Org+BouncyCastle+Crypto+Tls+SignerInputBuffer+SigStream")]
    class SignerInputBuffer_SigStream: crate::Org::BouncyCastle::Utilities::IO::BaseOutputStream {
        fields {
            pub s: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
        }
        methods {
            ctor fn New(s: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>);
            virtual(38) fn Write(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(s: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>) = ".ctor";
        }
    }
}
