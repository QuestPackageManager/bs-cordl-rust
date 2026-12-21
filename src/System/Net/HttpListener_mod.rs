use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpListener")]
cordl_type! {
    #[il2cpp("System.Net", "HttpListener", feature = "System+Net+HttpListener")]
    class HttpListener: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub tlsProvider: __il::Gc<crate::Mono::Security::Interface::MonoTlsProvider>,
            pub tlsSettings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>,
            pub certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>,
            pub auth_schemes: crate::System::Net::AuthenticationSchemes,
            pub prefixes: __il::Gc<crate::System::Net::HttpListenerPrefixCollection>,
            pub auth_selector: __il::Gc<crate::System::Net::AuthenticationSchemeSelector>,
            pub realm: __il::Gc<__il::Il2CppString>,
            pub ignore_write_exceptions: bool,
            pub listening: bool,
            pub disposed: bool,
            pub _internalLock: __il::Gc<__il::Il2CppObject>,
            pub registry: __il::Gc<crate::System::Collections::Hashtable>,
            pub ctx_queue: __il::Gc<crate::System::Collections::ArrayList>,
            pub wait_queue: __il::Gc<crate::System::Collections::ArrayList>,
            pub connections: __il::Gc<crate::System::Collections::Hashtable>,
            pub defaultServiceNames: __il::Gc<crate::System::Net::ServiceNameStore>,
            pub extendedProtectionPolicy: __il::Gc<crate::System::Security::Authentication::ExtendedProtection::ExtendedProtectionPolicy>,
        }
        methods {
            inst fn AddConnection(cnc: __il::Gc<crate::System::Net::HttpConnection>);
            inst fn BeginGetContext(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn CheckDisposed();
            inst fn Cleanup(close_existing: bool);
            inst fn Close_0() = "Close";
            inst fn Close__cordl_bool1(force: bool) = "Close";
            inst fn CreateSslStream(innerStream: __il::Gc<crate::System::IO::Stream>, ownsStream: bool, callback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>) -> __il::Gc<crate::System::Net::Security::SslStream>;
            inst fn EndGetContext(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Net::HttpListenerContext>;
            inst fn GetContext() -> __il::Gc<crate::System::Net::HttpListenerContext>;
            inst fn GetContextFromQueue() -> __il::Gc<crate::System::Net::HttpListenerContext>;
            inst fn LoadCertificateAndKey(addr: __il::Gc<crate::System::Net::IPAddress>, port: i32) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
            ctor fn New();
            inst fn RegisterContext(context: __il::Gc<crate::System::Net::HttpListenerContext>);
            inst fn RemoveConnection(cnc: __il::Gc<crate::System::Net::HttpConnection>);
            inst fn SelectAuthenticationScheme(context: __il::Gc<crate::System::Net::HttpListenerContext>) -> crate::System::Net::AuthenticationSchemes;
            inst fn Start();
            inst fn Stop();
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn UnregisterContext(context: __il::Gc<crate::System::Net::HttpListenerContext>);
            inst fn _ctor() = ".ctor";
            inst fn get_AuthenticationSchemeSelectorDelegate() -> __il::Gc<crate::System::Net::AuthenticationSchemeSelector>;
            inst fn get_AuthenticationSchemes() -> crate::System::Net::AuthenticationSchemes;
            inst fn get_IgnoreWriteExceptions() -> bool;
            inst fn get_IsListening() -> bool;
            inst fn get_Prefixes() -> __il::Gc<crate::System::Net::HttpListenerPrefixCollection>;
            inst fn get_Realm() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
