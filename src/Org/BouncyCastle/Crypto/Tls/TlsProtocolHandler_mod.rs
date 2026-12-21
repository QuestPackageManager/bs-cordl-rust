use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsProtocolHandler")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsProtocolHandler", feature = "Org+BouncyCastle+Crypto+Tls+TlsProtocolHandler")]
    class TlsProtocolHandler: crate::Org::BouncyCastle::Crypto::Tls::TlsClientProtocol {
        methods {
            ctor fn New_SecureRandom0(stream: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_Stream_SecureRandom1(input: __il::Gc<crate::System::IO::Stream>, output: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_SecureRandom0(stream: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_Stream_SecureRandom1(input: __il::Gc<crate::System::IO::Stream>, output: __il::Gc<crate::System::IO::Stream>, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
