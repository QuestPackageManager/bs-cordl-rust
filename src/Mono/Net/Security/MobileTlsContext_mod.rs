use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+MobileTlsContext")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "MobileTlsContext", feature = "Mono+Net+Security+MobileTlsContext")]
    class MobileTlsContext: __il::Il2CppObject, contract = MobileTlsContext_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub certificateValidator: __il::Gc<crate::Mono::Net::Security::ChainValidationHelper>,
            pub _Options_k__BackingField: __il::Gc<crate::Mono::Net::Security::MonoSslAuthenticationOptions>,
            pub _Parent_k__BackingField: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>,
            pub _IsServer_k__BackingField: bool,
            pub _TargetHost_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _ServerName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _AskForClientCertificate_k__BackingField: bool,
            pub _EnabledProtocols_k__BackingField: crate::System::Security::Authentication::SslProtocols,
            pub _ClientCertificates_k__BackingField: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>,
            pub _LocalServerCertificate_k__BackingField: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(16) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(1) fn Finalize();
            abstract(8) fn FinishHandshake();
            ctor fn New(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, options: __il::Gc<crate::Mono::Net::Security::MonoSslAuthenticationOptions>);
            abstract(14) fn PendingRenegotiation() -> bool;
            abstract(7) fn ProcessHandshake() -> bool;
            abstract(11) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> crate::System::ValueTuple_2<i32, bool>;
            abstract(15) fn Renegotiate();
            inst fn SelectClientCertificate(acceptableIssuers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            abstract(13) fn Shutdown();
            abstract(6) fn StartHandshake();
            inst fn ValidateCertificate(leaf: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>, chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>) -> bool;
            abstract(12) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> crate::System::ValueTuple_2<i32, bool>;
            inst fn _ctor(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, options: __il::Gc<crate::Mono::Net::Security::MonoSslAuthenticationOptions>) = ".ctor";
            inst fn get_AskForClientCertificate() -> bool;
            inst fn get_ClientCertificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>;
            abstract(5) fn get_IsAuthenticated() -> bool;
            inst fn get_IsServer() -> bool;
            abstract(9) fn get_LocalClientCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            inst fn get_LocalServerCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            inst fn get_Parent() -> __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>;
            abstract(10) fn get_RemoteCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>;
            inst fn get_ServerName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Settings() -> __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>;
            inst fn get_TargetHost() -> __il::Gc<__il::Il2CppString>;
            inst fn set_LocalServerCertificate(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>);
        }
    }
}
