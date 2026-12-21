use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Unity+UnityTlsContext")]
cordl_type! {
    #[il2cpp("Mono.Unity", "UnityTlsContext", feature = "Mono+Unity+UnityTlsContext")]
    class UnityTlsContext: crate::Mono::Net::Security::MobileTlsContext {
        fields {
            pub tlsContext: __il::Gc<__il::Il2CppObject>,
            pub requestedClientCertChain: __il::Gc<__il::Il2CppObject>,
            pub requestedClientKey: __il::Gc<__il::Il2CppObject>,
            pub readCallback: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_tlsctx_read_callback>,
            pub writeCallback: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_tlsctx_write_callback>,
            pub certificateCallback: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_tlsctx_certificate_callback>,
            pub verifyCallback: __il::Gc<crate::Mono::Unity::UnityTls_unitytls_tlsctx_x509verify_callback>,
            pub localClientCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>,
            pub remoteCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>,
            pub connectioninfo: __il::Gc<crate::Mono::Security::Interface::MonoTlsConnectionInfo>,
            pub isAuthenticated: bool,
            pub hasContext: bool,
            pub closedGraceful: bool,
            pub writeBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub readBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub handle: crate::System::Runtime::InteropServices::GCHandle,
            pub lastException: __il::Gc<crate::System::Exception>,
        }
        methods {
            static fn CertificateCallback_Il2CppObject_IntPtr_Il2CppObject_IntPtr_Il2CppObject0(userData: __il::Gc<__il::Il2CppObject>, ctx: __il::Gc<__il::Il2CppObject>, cn: __il::Gc<__il::Il2CppObject>, cnLen: crate::System::IntPtr, caList: __il::Gc<__il::Il2CppObject>, caListLen: crate::System::IntPtr, chain: __il::Gc<__il::Il2CppObject>, key: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>) = "CertificateCallback";
            inst fn CertificateCallback_IntPtr_Il2CppObject_IntPtr_Il2CppObject1(ctx: __il::Gc<__il::Il2CppObject>, cn: __il::Gc<__il::Il2CppObject>, cnLen: crate::System::IntPtr, caList: __il::Gc<__il::Il2CppObject>, caListLen: crate::System::IntPtr, chain: __il::Gc<__il::Il2CppObject>, key: __il::Gc<__il::Il2CppObject>, errorState: __il::Gc<__il::Il2CppObject>) = "CertificateCallback";
            virtual(16) fn Dispose(disposing: bool);
            static fn ExtractNativeKeyAndChainFromManagedCertificate(cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, errorState: __il::Gc<__il::Il2CppObject>, nativeCertChain: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, nativeKey: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>);
            virtual(8) fn FinishHandshake();
            ctor fn New(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, options: __il::Gc<crate::Mono::Net::Security::MonoSslAuthenticationOptions>);
            virtual(14) fn PendingRenegotiation() -> bool;
            virtual(7) fn ProcessHandshake() -> bool;
            virtual(11) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> crate::System::ValueTuple_2<i32, bool>;
            static fn ReadCallback_Il2CppObject_IntPtr_Il2CppObject0(userData: __il::Gc<__il::Il2CppObject>, buffer: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr = "ReadCallback";
            inst fn ReadCallback_IntPtr_Il2CppObject1(buffer: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr = "ReadCallback";
            virtual(15) fn Renegotiate();
            virtual(13) fn Shutdown();
            virtual(6) fn StartHandshake();
            static fn VerifyCallback_Il2CppObject_UnityTls_unitytls_x509list_ref_Il2CppObject0(userData: __il::Gc<__il::Il2CppObject>, chain: crate::Mono::Unity::UnityTls_unitytls_x509list_ref, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_x509verify_result = "VerifyCallback";
            inst fn VerifyCallback_UnityTls_unitytls_x509list_ref_Il2CppObject1(chain: crate::Mono::Unity::UnityTls_unitytls_x509list_ref, errorState: __il::Gc<__il::Il2CppObject>) -> crate::Mono::Unity::UnityTls_unitytls_x509verify_result = "VerifyCallback";
            virtual(12) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> crate::System::ValueTuple_2<i32, bool>;
            static fn WriteCallback_Il2CppObject_IntPtr_Il2CppObject0(userData: __il::Gc<__il::Il2CppObject>, data: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr = "WriteCallback";
            inst fn WriteCallback_IntPtr_Il2CppObject1(data: __il::Gc<__il::Il2CppObject>, bufferLen: crate::System::IntPtr, errorState: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr = "WriteCallback";
            inst fn _ctor(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, options: __il::Gc<crate::Mono::Net::Security::MonoSslAuthenticationOptions>) = ".ctor";
            virtual(5) fn get_IsAuthenticated() -> bool;
            virtual(9) fn get_LocalClientCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            virtual(10) fn get_RemoteCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>;
        }
    }
}
