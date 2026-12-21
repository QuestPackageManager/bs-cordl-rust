use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpListenerResponse")]
cordl_type! {
    #[il2cpp("System.Net", "HttpListenerResponse", feature = "System+Net+HttpListenerResponse")]
    class HttpListenerResponse: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub disposed: bool,
            pub content_encoding: __il::Gc<crate::System::Text::Encoding>,
            pub content_length: i64,
            pub cl_set: bool,
            pub content_type: __il::Gc<__il::Il2CppString>,
            pub cookies: __il::Gc<crate::System::Net::CookieCollection>,
            pub headers: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub keep_alive: bool,
            pub output_stream: __il::Gc<crate::System::Net::ResponseStream>,
            pub version: __il::Gc<crate::System::Version>,
            pub location: __il::Gc<__il::Il2CppString>,
            pub status_code: i32,
            pub status_description: __il::Gc<__il::Il2CppString>,
            pub chunked: bool,
            pub context: __il::Gc<crate::System::Net::HttpListenerContext>,
            pub HeadersSent: bool,
            pub headers_lock: __il::Gc<__il::Il2CppObject>,
            pub force_close_chunked: bool,
        }
        methods {
            inst fn Close_1() = "Close";
            inst fn Close_Il2CppArray__cordl_bool2(responseEntity: __il::Gc<__il::Il2CppArray<u8>>, willBlock: bool) = "Close";
            inst fn Close__cordl_bool0(force: bool) = "Close";
            static fn CookieToClientString(cookie: __il::Gc<crate::System::Net::Cookie>) -> __il::Gc<__il::Il2CppString>;
            static fn FormatHeaders(headers: __il::Gc<crate::System::Net::WebHeaderCollection>) -> __il::Gc<__il::Il2CppString>;
            static fn IsToken(value: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(context: __il::Gc<crate::System::Net::HttpListenerContext>);
            static fn QuotedString(cookie: __il::Gc<crate::System::Net::Cookie>, value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn SendHeaders(closing: bool, ms: __il::Gc<crate::System::IO::MemoryStream>);
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(context: __il::Gc<crate::System::Net::HttpListenerContext>) = ".ctor";
            inst fn get_ContentEncoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn get_ForceCloseChunked() -> bool;
            inst fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            inst fn get_OutputStream() -> __il::Gc<crate::System::IO::Stream>;
            inst fn get_SendChunked() -> bool;
            inst fn set_ContentLength64(value: i64);
            inst fn set_ContentType(value: __il::Gc<__il::Il2CppString>);
            inst fn set_SendChunked(value: bool);
            inst fn set_StatusCode(value: i32);
        }
    }
}
