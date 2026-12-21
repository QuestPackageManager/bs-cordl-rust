use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+Interface+MonoTlsSettings")]
cordl_type! {
    #[il2cpp("Mono.Security.Interface", "MonoTlsSettings", feature = "Mono+Security+Interface+MonoTlsSettings")]
    class MonoTlsSettings: __il::Il2CppObject {
        fields {
            pub _RemoteCertificateValidationCallback_k__BackingField: __il::Gc<crate::Mono::Security::Interface::MonoRemoteCertificateValidationCallback>,
            pub _ClientCertificateSelectionCallback_k__BackingField: __il::Gc<crate::Mono::Security::Interface::MonoLocalCertificateSelectionCallback>,
            pub _CertificateValidationTime_k__BackingField: crate::System::Nullable_1<crate::System::DateTime>,
            pub _TrustAnchors_k__BackingField: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>,
            pub _UserSettings_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _CertificateSearchPaths_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _SendCloseNotify_k__BackingField: bool,
            pub _ClientCertificateIssuers_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _DisallowUnauthenticatedCertificateRequest_k__BackingField: bool,
            pub _EnabledProtocols_k__BackingField: crate::System::Nullable_1<crate::Mono::Security::Interface::TlsProtocols>,
            pub _EnabledCiphers_k__BackingField: __il::Gc<__il::Il2CppArray<crate::Mono::Security::Interface::CipherSuiteCode>>,
            pub cloned: bool,
            pub checkCertName: bool,
            pub checkCertRevocationStatus: bool,
            pub useServicePointManagerCallback: crate::System::Nullable_1<bool>,
            pub skipSystemValidators: bool,
            pub callbackNeedsChain: bool,
            pub certificateValidator: __il::Gc<crate::Mono::Security::Interface::ICertificateValidator>,
        }
        methods {
            inst fn Clone() -> __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>;
            inst fn CloneWithValidator(validator: __il::Gc<crate::Mono::Security::Interface::ICertificateValidator>) -> __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>;
            static fn CopyDefaultSettings() -> __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>;
            ctor fn New_0();
            ctor fn New_MonoTlsSettings1(other: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_MonoTlsSettings1(other: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>) = ".ctor";
            inst fn get_CallbackNeedsCertificateChain() -> bool;
            inst fn get_CertificateSearchPaths() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_CertificateValidationTime() -> crate::System::Nullable_1<crate::System::DateTime>;
            inst fn get_CertificateValidator() -> __il::Gc<crate::Mono::Security::Interface::ICertificateValidator>;
            inst fn get_ClientCertificateIssuers() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_ClientCertificateSelectionCallback() -> __il::Gc<crate::Mono::Security::Interface::MonoLocalCertificateSelectionCallback>;
            static fn get_DefaultSettings() -> __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>;
            inst fn get_DisallowUnauthenticatedCertificateRequest() -> bool;
            inst fn get_EnabledCiphers() -> __il::Gc<__il::Il2CppArray<crate::Mono::Security::Interface::CipherSuiteCode>>;
            inst fn get_EnabledProtocols() -> crate::System::Nullable_1<crate::Mono::Security::Interface::TlsProtocols>;
            inst fn get_RemoteCertificateValidationCallback() -> __il::Gc<crate::Mono::Security::Interface::MonoRemoteCertificateValidationCallback>;
            inst fn get_SendCloseNotify() -> bool;
            inst fn get_TrustAnchors() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>;
            inst fn get_UseServicePointManagerCallback() -> crate::System::Nullable_1<bool>;
            inst fn get_UserSettings() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_CertificateSearchPaths(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_CertificateValidationTime(value: crate::System::Nullable_1<crate::System::DateTime>);
            inst fn set_ClientCertificateIssuers(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_ClientCertificateSelectionCallback(value: __il::Gc<crate::Mono::Security::Interface::MonoLocalCertificateSelectionCallback>);
            inst fn set_DisallowUnauthenticatedCertificateRequest(value: bool);
            inst fn set_EnabledCiphers(value: __il::Gc<__il::Il2CppArray<crate::Mono::Security::Interface::CipherSuiteCode>>);
            inst fn set_EnabledProtocols(value: crate::System::Nullable_1<crate::Mono::Security::Interface::TlsProtocols>);
            inst fn set_RemoteCertificateValidationCallback(value: __il::Gc<crate::Mono::Security::Interface::MonoRemoteCertificateValidationCallback>);
            inst fn set_SendCloseNotify(value: bool);
            inst fn set_TrustAnchors(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>);
            inst fn set_UseServicePointManagerCallback(value: crate::System::Nullable_1<bool>);
            inst fn set_UserSettings(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
