use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Security+SslStream")]
cordl_type! {
    #[il2cpp("System.Net.Security", "SslStream", feature = "System+Net+Security+SslStream")]
    class SslStream: crate::System::Net::Security::AuthenticatedStream {
        fields {
            pub provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>,
            pub settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>,
            pub validationCallback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>,
            pub selectionCallback: __il::Gc<crate::System::Net::Security::LocalCertificateSelectionCallback>,
            pub _cordl_impl: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>,
            pub explicitSettings: bool,
        }
        methods {
            virtual(43) fn AuthenticateAsClient(targetHost: __il::Gc<__il::Il2CppString>, clientCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, enabledSslProtocols: crate::System::Security::Authentication::SslProtocols, checkCertificateRevocation: bool);
            virtual(47) fn AuthenticateAsClientAsync(targetHost: __il::Gc<__il::Il2CppString>, clientCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, enabledSslProtocols: crate::System::Security::Authentication::SslProtocols, checkCertificateRevocation: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(46) fn AuthenticateAsServer(serverCertificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, clientCertificateRequired: bool, enabledSslProtocols: crate::System::Security::Authentication::SslProtocols, checkCertificateRevocation: bool);
            virtual(44) fn BeginAuthenticateAsClient(targetHost: __il::Gc<__il::Il2CppString>, clientCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, enabledSslProtocols: crate::System::Security::Authentication::SslProtocols, checkCertificateRevocation: bool, asyncCallback: __il::Gc<crate::System::AsyncCallback>, asyncState: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn CheckDisposed();
            virtual(22) fn Dispose(disposing: bool);
            virtual(45) fn EndAuthenticateAsClient(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(23) fn Flush();
            virtual(24) fn FlushAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn GetProvider() -> __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>;
            ctor fn New_MonoTlsProvider_MonoTlsSettings2(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, provider: __il::Gc<crate::Mono::Security::Interface::MonoTlsProvider>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>);
            ctor fn New_RemoteCertificateValidationCallback0(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, userCertificateValidationCallback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>);
            ctor fn New_RemoteCertificateValidationCallback_LocalCertificateSelectionCallback1(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, userCertificateValidationCallback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>, userCertificateSelectionCallback: __il::Gc<crate::System::Net::Security::LocalCertificateSelectionCallback>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(27) fn ReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            inst fn SetAndVerifySelectionCallback(callback: __il::Gc<crate::System::Net::Security::LocalCertificateSelectionCallback>);
            inst fn SetAndVerifyValidationCallback(callback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>);
            virtual(34) fn SetLength(value: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(31) fn WriteAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor_MonoTlsProvider_MonoTlsSettings2(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, provider: __il::Gc<crate::Mono::Security::Interface::MonoTlsProvider>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>) = ".ctor";
            inst fn _ctor_RemoteCertificateValidationCallback0(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, userCertificateValidationCallback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>) = ".ctor";
            inst fn _ctor_RemoteCertificateValidationCallback_LocalCertificateSelectionCallback1(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool, userCertificateValidationCallback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>, userCertificateSelectionCallback: __il::Gc<crate::System::Net::Security::LocalCertificateSelectionCallback>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(10) fn get_CanTimeout() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            inst fn get_Impl() -> __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>;
            inst fn get_InternalTargetHost() -> __il::Gc<__il::Il2CppString>;
            virtual(42) fn get_IsAuthenticated() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(48) fn get_LocalCertificate() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            virtual(13) fn get_Position() -> i64;
            virtual(15) fn get_ReadTimeout() -> i32;
            virtual(17) fn get_WriteTimeout() -> i32;
            virtual(14) fn set_Position(value: i64);
            virtual(16) fn set_ReadTimeout(value: i32);
            virtual(18) fn set_WriteTimeout(value: i32);
        }
    }
}
