use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsExtensionsUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsExtensionsUtilities", feature = "Org+BouncyCastle+Crypto+Tls+TlsExtensionsUtilities")]
    class TlsExtensionsUtilities: __il::Il2CppObject, contract = TlsExtensionsUtilities_Methods {
        methods {
            static fn AddClientCertificateTypeExtensionClient(extensions: __il::Gc<crate::System::Collections::IDictionary>, certificateTypes: __il::Gc<__il::Il2CppArray<u8>>);
            static fn AddClientCertificateTypeExtensionServer(extensions: __il::Gc<crate::System::Collections::IDictionary>, certificateType: u8);
            static fn AddEncryptThenMacExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>);
            static fn AddExtendedMasterSecretExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>);
            static fn AddHeartbeatExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, heartbeatExtension: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::HeartbeatExtension>);
            static fn AddMaxFragmentLengthExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, maxFragmentLength: u8);
            static fn AddPaddingExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, dataLength: i32);
            static fn AddServerCertificateTypeExtensionClient(extensions: __il::Gc<crate::System::Collections::IDictionary>, certificateTypes: __il::Gc<__il::Il2CppArray<u8>>);
            static fn AddServerCertificateTypeExtensionServer(extensions: __il::Gc<crate::System::Collections::IDictionary>, certificateType: u8);
            static fn AddServerNameExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, serverNameList: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ServerNameList>);
            static fn AddStatusRequestExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>, statusRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatusRequest>);
            static fn AddTruncatedHMacExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>);
            static fn CreateCertificateTypeExtensionClient(certificateTypes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateCertificateTypeExtensionServer(certificateType: u8) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateEmptyExtensionData() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateEncryptThenMacExtension() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateExtendedMasterSecretExtension() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateHeartbeatExtension(heartbeatExtension: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::HeartbeatExtension>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateMaxFragmentLengthExtension(maxFragmentLength: u8) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreatePaddingExtension(dataLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateServerNameExtension(serverNameList: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ServerNameList>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateStatusRequestExtension(statusRequest: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatusRequest>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateTruncatedHMacExtension() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn EnsureExtensionsInitialised(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::System::Collections::IDictionary>;
            static fn GetClientCertificateTypeExtensionClient(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetClientCertificateTypeExtensionServer(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> i16;
            static fn GetHeartbeatExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::HeartbeatExtension>;
            static fn GetMaxFragmentLengthExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> i16;
            static fn GetPaddingExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> i32;
            static fn GetServerCertificateTypeExtensionClient(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetServerCertificateTypeExtensionServer(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> i16;
            static fn GetServerNameExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ServerNameList>;
            static fn GetStatusRequestExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatusRequest>;
            static fn HasEncryptThenMacExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> bool;
            static fn HasExtendedMasterSecretExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> bool;
            static fn HasTruncatedHMacExtension(extensions: __il::Gc<crate::System::Collections::IDictionary>) -> bool;
            ctor fn New();
            static fn ReadCertificateTypeExtensionClient(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ReadCertificateTypeExtensionServer(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> u8;
            static fn ReadEmptyExtensionData(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn ReadEncryptThenMacExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn ReadExtendedMasterSecretExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn ReadHeartbeatExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::HeartbeatExtension>;
            static fn ReadMaxFragmentLengthExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> u8;
            static fn ReadPaddingExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            static fn ReadServerNameExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::ServerNameList>;
            static fn ReadStatusRequestExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::CertificateStatusRequest>;
            static fn ReadTruncatedHMacExtension(extensionData: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
