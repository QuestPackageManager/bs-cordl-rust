use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpConnection")]
cordl_type! {
    #[il2cpp("System.Net", "HttpConnection", feature = "System+Net+HttpConnection")]
    class HttpConnection: __il::Il2CppObject {
        fields {
            pub sock: __il::Gc<crate::System::Net::Sockets::Socket>,
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub epl: __il::Gc<crate::System::Net::EndPointListener>,
            pub ms: __il::Gc<crate::System::IO::MemoryStream>,
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub context: __il::Gc<crate::System::Net::HttpListenerContext>,
            pub current_line: __il::Gc<crate::System::Text::StringBuilder>,
            pub prefix: __il::Gc<crate::System::Net::ListenerPrefix>,
            pub i_stream: __il::Gc<crate::System::Net::RequestStream>,
            pub o_stream: __il::Gc<crate::System::Net::ResponseStream>,
            pub chunked: bool,
            pub reuses: i32,
            pub context_bound: bool,
            pub secure: bool,
            pub cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>,
            pub s_timeout: i32,
            pub timer: __il::Gc<crate::System::Threading::Timer>,
            pub local_ep: __il::Gc<crate::System::Net::IPEndPoint>,
            pub last_listener: __il::Gc<crate::System::Net::HttpListener>,
            pub client_cert_errors: __il::Gc<__il::Il2CppArray<i32>>,
            pub client_cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>,
            pub ssl_stream: __il::Gc<crate::System::Net::Security::SslStream>,
            pub input_state: crate::System::Net::HttpConnection_InputState,
            pub line_state: crate::System::Net::HttpConnection_LineState,
            pub position: i32,
        }
        types {
            #[cfg(feature = "System+Net+HttpConnection+InputState")]
            pub InputState = crate::System::Net::HttpConnection_InputState;
            #[cfg(feature = "System+Net+HttpConnection+LineState")]
            pub LineState = crate::System::Net::HttpConnection_LineState;
        }
        methods {
            inst fn BeginReadRequest();
            inst fn Close(force_close: bool);
            inst fn CloseSocket();
            inst fn GetRequestStream(chunked: bool, contentlength: i64) -> __il::Gc<crate::System::Net::RequestStream>;
            inst fn GetResponseStream() -> __il::Gc<crate::System::Net::ResponseStream>;
            inst fn Init();
            ctor fn New(sock: __il::Gc<crate::System::Net::Sockets::Socket>, epl: __il::Gc<crate::System::Net::EndPointListener>, secure: bool, cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>);
            static fn OnRead(ares: __il::Gc<crate::System::IAsyncResult>);
            inst fn OnReadInternal(ares: __il::Gc<crate::System::IAsyncResult>);
            inst fn OnTimeout(unused: __il::Gc<__il::Il2CppObject>);
            inst fn ProcessInput(ms: __il::Gc<crate::System::IO::MemoryStream>) -> bool;
            inst fn ReadLine(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32, used: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppString>;
            inst fn RemoveConnection();
            inst fn SendError_1() = "SendError";
            inst fn SendError_Il2CppString_i32_0(msg: __il::Gc<__il::Il2CppString>, status: i32) = "SendError";
            inst fn Unbind();
            inst fn __ctor_b__24_0(t: __il::Gc<__il::Il2CppObject>, c: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, ch: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>, e: crate::System::Net::Security::SslPolicyErrors) -> bool = "<.ctor>b__24_0";
            inst fn _ctor(sock: __il::Gc<crate::System::Net::Sockets::Socket>, epl: __il::Gc<crate::System::Net::EndPointListener>, secure: bool, cert: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>) = ".ctor";
            inst fn get_IsSecure() -> bool;
            inst fn get_LocalEndPoint() -> __il::Gc<crate::System::Net::IPEndPoint>;
            inst fn get_Reuses() -> i32;
            inst fn set_Prefix(value: __il::Gc<crate::System::Net::ListenerPrefix>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+HttpConnection+InputState")]
cordl_type! {
    #[il2cpp("System.Net", "HttpConnection/InputState")]
    enum HttpConnection_InputState: i32 {
        Headers = 1i32,
        RequestLine = 0i32,
    }
}
#[cfg(feature = "cordl_class_System+Net+HttpConnection+LineState")]
cordl_type! {
    #[il2cpp("System.Net", "HttpConnection/LineState")]
    enum HttpConnection_LineState: i32 {
        CR = 1i32,
        LF = 2i32,
        None = 0i32,
    }
}
