use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+MonoTlsStream")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "MonoTlsStream", feature = "Mono+Net+Security+MonoTlsStream")]
    class MonoTlsStream: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub provider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>,
            pub networkStream: __il::Gc<crate::System::Net::Sockets::NetworkStream>,
            pub request: __il::Gc<crate::System::Net::HttpWebRequest>,
            pub settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>,
            pub sslStream: __il::Gc<crate::System::Net::Security::SslStream>,
            pub sslStreamLock: __il::Gc<__il::Il2CppObject>,
            pub status: crate::System::Net::WebExceptionStatus,
            pub _CertificateValidationFailed_k__BackingField: bool,
        }
        methods {
            inst fn CloseSslStream();
            inst fn CreateStream(tunnel: __il::Gc<crate::System::Net::WebConnectionTunnel>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            inst fn Dispose();
            ctor fn New(request: __il::Gc<crate::System::Net::HttpWebRequest>, networkStream: __il::Gc<crate::System::Net::Sockets::NetworkStream>);
            inst fn _ctor(request: __il::Gc<crate::System::Net::HttpWebRequest>, networkStream: __il::Gc<crate::System::Net::Sockets::NetworkStream>) = ".ctor";
            inst fn get_CertificateValidationFailed() -> bool;
            inst fn get_ExceptionStatus() -> crate::System::Net::WebExceptionStatus;
            inst fn get_Request() -> __il::Gc<crate::System::Net::HttpWebRequest>;
            inst fn set_CertificateValidationFailed(value: bool);
        }
    }
}
