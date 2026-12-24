use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsServer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsServer", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsServer")]
    class AbstractTlsServer: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsPeer, contract = AbstractTlsServer_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsPeer,
            crate::Org::BouncyCastle::Crypto::Tls::TlsServer,
        }
        fields {
            pub mCipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>,
            pub mContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsServerContext>,
            pub mClientVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>,
            pub mOfferedCipherSuites: __il::Gc<__il::Il2CppArray<i32>>,
            pub mOfferedCompressionMethods: __il::Gc<__il::Il2CppArray<u8>>,
            pub mClientExtensions: __il::Gc<crate::System::Collections::IDictionary>,
            pub mEncryptThenMacOffered: bool,
            pub mMaxFragmentLengthOffered: i16,
            pub mTruncatedHMacOffered: bool,
            pub mSupportedSignatureAlgorithms: __il::Gc<crate::System::Collections::IList>,
            pub mEccCipherSuitesOffered: bool,
            pub mNamedCurves: __il::Gc<__il::Il2CppArray<i32>>,
            pub mClientECPointFormats: __il::Gc<__il::Il2CppArray<u8>>,
            pub mServerECPointFormats: __il::Gc<__il::Il2CppArray<u8>>,
            pub mServerVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>,
            pub mSelectedCipherSuite: i32,
            pub mSelectedCompressionMethod: u8,
            pub mServerExtensions: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            virtual(46) fn CheckServerExtensions() -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(65) fn GetCertificateRequest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateRequest>;
            virtual(63) fn GetCertificateStatus() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatus>;
            virtual(22) fn GetCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>;
            abstract(47) fn GetCipherSuites() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(21) fn GetCompression() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCompression>;
            inst fn GetCompressionMethods() -> __il::Gc<__il::Il2CppArray<u8>>;
            abstract(62) fn GetCredentials() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials>;
            abstract(64) fn GetKeyExchange() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsKeyExchange>;
            virtual(68) fn GetNewSessionTicket() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::NewSessionTicket>;
            virtual(58) fn GetSelectedCipherSuite() -> i32;
            virtual(59) fn GetSelectedCompressionMethod() -> u8;
            virtual(60) fn GetServerExtensions() -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(61) fn GetServerSupplementalData() -> __il::Gc<crate::System::Collections::IList>;
            virtual(57) fn GetServerVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(51) fn Init(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsServerContext>);
            ctor fn New_0();
            ctor fn New_TlsCipherFactory1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>);
            virtual(67) fn NotifyClientCertificate(clientCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>);
            virtual(52) fn NotifyClientVersion(clientVersion: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>);
            virtual(53) fn NotifyFallback(isFallback: bool);
            virtual(54) fn NotifyOfferedCipherSuites(offeredCipherSuites: __il::Gc<__il::Il2CppArray<i32>>);
            virtual(55) fn NotifyOfferedCompressionMethods(offeredCompressionMethods: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(56) fn ProcessClientExtensions(clientExtensions: __il::Gc<crate::System::Collections::IDictionary>);
            virtual(66) fn ProcessClientSupplementalData(clientSupplementalData: __il::Gc<crate::System::Collections::IList>);
            virtual(50) fn SupportsClientEccCapabilities(namedCurves: __il::Gc<__il::Il2CppArray<i32>>, ecPointFormats: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_TlsCipherFactory1(cipherFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipherFactory>) = ".ctor";
            virtual(44) fn get_AllowEncryptThenMac() -> bool;
            virtual(45) fn get_AllowTruncatedHMac() -> bool;
            virtual(48) fn get_MaximumVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
            virtual(49) fn get_MinimumVersion() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ProtocolVersion>;
        }
    }
}
