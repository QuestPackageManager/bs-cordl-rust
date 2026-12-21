use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+TlsStream")]
cordl_type! {
    #[il2cpp("System.Net", "TlsStream", feature = "System+Net+TlsStream")]
    class TlsStream: crate::System::Net::Sockets::NetworkStream {
        fields {
            pub _sslStream: __il::Gc<crate::System::Net::Security::SslStream>,
            pub _host: __il::Gc<__il::Il2CppString>,
            pub _clientCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>,
        }
        methods {
            inst fn AuthenticateAsClient();
            inst fn BeginAuthenticateAsClient(asyncCallback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(21) fn Close();
            inst fn EndAuthenticateAsClient(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(result: __il::Gc<crate::System::IAsyncResult>);
            ctor fn New(stream: __il::Gc<crate::System::Net::Sockets::NetworkStream>, socket: __il::Gc<crate::System::Net::Sockets::Socket>, host: __il::Gc<__il::Il2CppString>, clientCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) -> i32;
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32);
            inst fn _ctor(stream: __il::Gc<crate::System::Net::Sockets::NetworkStream>, socket: __il::Gc<crate::System::Net::Sockets::Socket>, host: __il::Gc<__il::Il2CppString>, clientCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>) = ".ctor";
        }
    }
}
