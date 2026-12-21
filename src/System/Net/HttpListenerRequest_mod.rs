use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpListenerRequest")]
cordl_type! {
    #[il2cpp("System.Net", "HttpListenerRequest", feature = "System+Net+HttpListenerRequest")]
    class HttpListenerRequest: __il::Il2CppObject {
        fields {
            pub accept_types: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub content_length: i64,
            pub cl_set: bool,
            pub cookies: __il::Gc<crate::System::Net::CookieCollection>,
            pub headers: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub method: __il::Gc<__il::Il2CppString>,
            pub input_stream: __il::Gc<crate::System::IO::Stream>,
            pub version: __il::Gc<crate::System::Version>,
            pub query_string: __il::Gc<crate::System::Collections::Specialized::NameValueCollection>,
            pub raw_url: __il::Gc<__il::Il2CppString>,
            pub url: __il::Gc<crate::System::Uri>,
            pub referrer: __il::Gc<crate::System::Uri>,
            pub user_languages: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub context: __il::Gc<crate::System::Net::HttpListenerContext>,
            pub is_chunked: bool,
            pub ka_set: bool,
            pub keep_alive: bool,
        }
        methods {
            inst fn AddHeader(header: __il::Gc<__il::Il2CppString>);
            inst fn CreateQueryString(query: __il::Gc<__il::Il2CppString>);
            inst fn FinishInitialization() -> bool;
            inst fn FlushInput() -> bool;
            static fn IsPredefinedScheme(scheme: __il::Gc<__il::Il2CppString>) -> bool;
            static fn MaybeUri(s: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(context: __il::Gc<crate::System::Net::HttpListenerContext>);
            inst fn SetRequestLine(req: __il::Gc<__il::Il2CppString>);
            static fn Unquote(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(context: __il::Gc<crate::System::Net::HttpListenerContext>) = ".ctor";
            inst fn get_HasEntityBody() -> bool;
            inst fn get_Headers() -> __il::Gc<crate::System::Collections::Specialized::NameValueCollection>;
            inst fn get_InputStream() -> __il::Gc<crate::System::IO::Stream>;
            inst fn get_IsSecureConnection() -> bool;
            inst fn get_KeepAlive() -> bool;
            inst fn get_LocalEndPoint() -> __il::Gc<crate::System::Net::IPEndPoint>;
            inst fn get_ProtocolVersion() -> __il::Gc<crate::System::Version>;
            inst fn get_Url() -> __il::Gc<crate::System::Uri>;
            inst fn get_UserHostAddress() -> __il::Gc<__il::Il2CppString>;
            inst fn get_UserHostName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
