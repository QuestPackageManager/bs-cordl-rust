use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509ChainImplMono")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509ChainImplMono", feature = "System+Security+Cryptography+X509Certificates+X509ChainImplMono")]
    class X509ChainImplMono: crate::System::Security::Cryptography::X509Certificates::X509ChainImpl {
        fields {
            pub location: crate::System::Security::Cryptography::X509Certificates::StoreLocation,
            pub elements: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElementCollection>,
            pub policy: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainPolicy>,
            pub status: __il::Gc<__il::Il2CppArray<crate::System::Security::Cryptography::X509Certificates::X509ChainStatus>>,
            pub max_path_length: i32,
            pub working_issuer_name: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X500DistinguishedName>,
            pub working_public_key: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>,
            pub bce_restriction: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElement>,
            pub roots: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>,
            pub cas: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>,
            pub root_store: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Store>,
            pub ca_store: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Store>,
            pub user_root_store: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Store>,
            pub user_ca_store: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Store>,
            pub collection: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>,
        }
        methods {
            virtual(9) fn AddStatus(error: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags);
            virtual(8) fn Build(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            inst fn BuildChainFrom(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags;
            static fn CheckCrls(subject: __il::Gc<__il::Il2CppString>, ski: __il::Gc<__il::Il2CppString>, store: __il::Gc<crate::Mono::Security::X509::X509Store>) -> __il::Gc<crate::Mono::Security::X509::X509Crl>;
            inst fn CheckRevocationOnChain(flag: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags);
            inst fn CheckRevocation_X509Certificate2_1(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>, ca_cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>, online: bool) -> crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags = "CheckRevocation";
            inst fn CheckRevocation_i32_0(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>, ca: i32, online: bool) -> crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags = "CheckRevocation";
            inst fn FindCrl(caCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> __il::Gc<crate::Mono::Security::X509::X509Crl>;
            inst fn FindParent(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>;
            static fn GetAuthorityKeyIdentifier_X509Certificate2_0(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> __il::Gc<__il::Il2CppString> = "GetAuthorityKeyIdentifier";
            static fn GetAuthorityKeyIdentifier_X509Crl1(crl: __il::Gc<crate::Mono::Security::X509::X509Crl>) -> __il::Gc<__il::Il2CppString> = "GetAuthorityKeyIdentifier";
            static fn GetAuthorityKeyIdentifier_X509Extension2(ext: __il::Gc<crate::Mono::Security::X509::X509Extension>) -> __il::Gc<__il::Il2CppString> = "GetAuthorityKeyIdentifier";
            inst fn GetSubjectKeyIdentifier(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> __il::Gc<__il::Il2CppString>;
            inst fn IsChainComplete(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            inst fn IsSelfIssued(certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>) -> bool;
            inst fn IsSignedWith(_cordl_signed: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>, pubkey: __il::Gc<crate::System::Security::Cryptography::AsymmetricAlgorithm>) -> bool;
            ctor fn New(useMachineContext: bool);
            inst fn PrepareForNextCertificate(n: i32);
            inst fn Process(n: i32);
            inst fn ProcessCertificateExtensions(element: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElement>);
            inst fn ProcessCrlEntryExtensions(entry: __il::Gc<crate::Mono::Security::X509::X509Crl_X509CrlEntry>) -> bool;
            inst fn ProcessCrlExtensions(crl: __il::Gc<crate::Mono::Security::X509::X509Crl>) -> bool;
            virtual(10) fn Reset();
            inst fn SelectBestFromCollection(child: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>, c: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>;
            inst fn ValidateChain(flag: crate::System::Security::Cryptography::X509Certificates::X509ChainStatusFlags);
            inst fn WrapUp();
            inst fn _ctor(useMachineContext: bool) = ".ctor";
            inst fn get_CertificateAuthorities() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>;
            inst fn get_CertificateCollection() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>;
            virtual(6) fn get_ChainElements() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElementCollection>;
            virtual(7) fn get_ChainPolicy() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainPolicy>;
            virtual(5) fn get_IsValid() -> bool;
            inst fn get_LMCAStore() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Store>;
            inst fn get_LMRootStore() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Store>;
            inst fn get_Roots() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>;
            inst fn get_UserCAStore() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Store>;
            inst fn get_UserRootStore() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Store>;
        }
    }
}
