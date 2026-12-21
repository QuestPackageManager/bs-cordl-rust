use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SessionParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SessionParameters", feature = "Org+BouncyCastle+Crypto+Tls+SessionParameters")]
    class SessionParameters: __il::Il2CppObject {
        fields {
            pub mCipherSuite: i32,
            pub mCompressionAlgorithm: u8,
            pub mMasterSecret: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPeerCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>,
            pub mPskIdentity: __il::Gc<__il::Il2CppArray<u8>>,
            pub mSrpIdentity: __il::Gc<__il::Il2CppArray<u8>>,
            pub mEncodedServerExtensions: __il::Gc<__il::Il2CppArray<u8>>,
            pub mExtendedMasterSecret: bool,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Tls+SessionParameters+Builder")]
            pub Builder = crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder;
        }
        methods {
            inst fn Clear();
            inst fn Copy() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters>;
            ctor fn New(cipherSuite: i32, compressionAlgorithm: u8, masterSecret: __il::Gc<__il::Il2CppArray<u8>>, peerCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>, pskIdentity: __il::Gc<__il::Il2CppArray<u8>>, srpIdentity: __il::Gc<__il::Il2CppArray<u8>>, encodedServerExtensions: __il::Gc<__il::Il2CppArray<u8>>, extendedMasterSecret: bool);
            inst fn ReadServerExtensions() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn _ctor(cipherSuite: i32, compressionAlgorithm: u8, masterSecret: __il::Gc<__il::Il2CppArray<u8>>, peerCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>, pskIdentity: __il::Gc<__il::Il2CppArray<u8>>, srpIdentity: __il::Gc<__il::Il2CppArray<u8>>, encodedServerExtensions: __il::Gc<__il::Il2CppArray<u8>>, extendedMasterSecret: bool) = ".ctor";
            inst fn get_CipherSuite() -> i32;
            inst fn get_CompressionAlgorithm() -> u8;
            inst fn get_IsExtendedMasterSecret() -> bool;
            inst fn get_MasterSecret() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_PeerCertificate() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>;
            inst fn get_PskIdentity() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_SrpIdentity() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SessionParameters+Builder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SessionParameters/Builder", feature = "Org+BouncyCastle+Crypto+Tls+SessionParameters+Builder")]
    class SessionParameters_Builder: __il::Il2CppObject {
        fields {
            pub mCipherSuite: i32,
            pub mCompressionAlgorithm: i16,
            pub mMasterSecret: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPeerCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>,
            pub mPskIdentity: __il::Gc<__il::Il2CppArray<u8>>,
            pub mSrpIdentity: __il::Gc<__il::Il2CppArray<u8>>,
            pub mEncodedServerExtensions: __il::Gc<__il::Il2CppArray<u8>>,
            pub mExtendedMasterSecret: bool,
        }
        methods {
            inst fn Build() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters>;
            ctor fn New();
            inst fn SetCipherSuite(cipherSuite: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder>;
            inst fn SetCompressionAlgorithm(compressionAlgorithm: u8) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder>;
            inst fn SetExtendedMasterSecret(extendedMasterSecret: bool) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder>;
            inst fn SetMasterSecret(masterSecret: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder>;
            inst fn SetPeerCertificate(peerCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder>;
            inst fn SetPskIdentity(pskIdentity: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder>;
            inst fn SetServerExtensions(serverExtensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder>;
            inst fn SetSrpIdentity(srpIdentity: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SessionParameters_Builder>;
            inst fn Validate(condition: bool, parameter: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
