use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebConnection")]
cordl_type! {
    #[il2cpp("System.Net", "WebConnection", feature = "System+Net+WebConnection")]
    class WebConnection: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub ntlm_credentials: __il::Gc<crate::System::Net::NetworkCredential>,
            pub ntlm_authenticated: bool,
            pub unsafe_sharing: bool,
            pub networkStream: __il::Gc<crate::System::IO::Stream>,
            pub socket: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub monoTlsStream: __il::Gc<crate::Mono::Net::Security::MonoTlsStream>,
            pub tunnel: __il::Gc<crate::System::Net::WebConnectionTunnel>,
            pub disposed: i32,
            pub _ServicePoint_k__BackingField: __il::Gc<crate::System::Net::ServicePoint>,
            pub idleSince: crate::System::DateTime,
            pub currentOperation: __il::Gc<crate::System::Net::WebOperation>,
        }
        methods {
            inst fn CanReuse() -> bool;
            inst fn CanReuseConnection(operation: __il::Gc<crate::System::Net::WebOperation>) -> bool;
            inst fn CheckReusable() -> bool;
            inst fn Close(reset: bool);
            inst fn CloseSocket();
            inst fn Connect(operation: __il::Gc<crate::System::Net::WebOperation>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Continue(next: __il::Gc<crate::System::Net::WebOperation>) -> bool;
            inst fn CreateStream(operation: __il::Gc<crate::System::Net::WebOperation>, reused: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn Dispose_1() = "Dispose";
            inst fn Dispose__cordl_bool0(disposing: bool) = "Dispose";
            static fn GetException(status: crate::System::Net::WebExceptionStatus, error: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Net::WebException>;
            inst fn InitConnection(operation: __il::Gc<crate::System::Net::WebOperation>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::WebRequestStream>>>;
            ctor fn New(sPoint: __il::Gc<crate::System::Net::ServicePoint>);
            inst fn PrepareSharingNtlm(operation: __il::Gc<crate::System::Net::WebOperation>) -> bool;
            static fn ReadLine(buffer: __il::Gc<__il::Il2CppArray<u8>>, start: __il::ByRefMut<i32>, max: i32, output: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn Reset();
            inst fn ResetNtlm();
            inst fn StartOperation(operation: __il::Gc<crate::System::Net::WebOperation>, reused: bool) -> bool;
            inst fn _ctor(sPoint: __il::Gc<crate::System::Net::ServicePoint>) = ".ctor";
            inst fn get_Closed() -> bool;
            inst fn get_IdleSince() -> crate::System::DateTime;
            inst fn get_NtlmAuthenticated() -> bool;
            inst fn get_NtlmCredential() -> __il::Gc<crate::System::Net::NetworkCredential>;
            inst fn get_ServicePoint() -> __il::Gc<crate::System::Net::ServicePoint>;
            inst fn get_UnsafeAuthenticatedConnectionSharing() -> bool;
            inst fn set_NtlmAuthenticated(value: bool);
            inst fn set_NtlmCredential(value: __il::Gc<crate::System::Net::NetworkCredential>);
            inst fn set_UnsafeAuthenticatedConnectionSharing(value: bool);
        }
    }
}
