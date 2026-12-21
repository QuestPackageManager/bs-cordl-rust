use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+HttpResponseMessage")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpResponseMessage", feature = "System+Net+Http+HttpResponseMessage")]
    class HttpResponseMessage: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub headers: __il::Gc<crate::System::Net::Http::Headers::HttpResponseHeaders>,
            pub reasonPhrase: __il::Gc<__il::Il2CppString>,
            pub statusCode: crate::System::Net::HttpStatusCode,
            pub version: __il::Gc<crate::System::Version>,
            pub disposed: bool,
            pub _Content_k__BackingField: __il::Gc<crate::System::Net::Http::HttpContent>,
            pub _RequestMessage_k__BackingField: __il::Gc<crate::System::Net::Http::HttpRequestMessage>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EnsureSuccessStatusCode() -> __il::Gc<crate::System::Net::Http::HttpResponseMessage>;
            ctor fn New(statusCode: crate::System::Net::HttpStatusCode);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(statusCode: crate::System::Net::HttpStatusCode) = ".ctor";
            inst fn get_Content() -> __il::Gc<crate::System::Net::Http::HttpContent>;
            inst fn get_Headers() -> __il::Gc<crate::System::Net::Http::Headers::HttpResponseHeaders>;
            inst fn get_IsSuccessStatusCode() -> bool;
            inst fn get_ReasonPhrase() -> __il::Gc<__il::Il2CppString>;
            inst fn get_StatusCode() -> crate::System::Net::HttpStatusCode;
            inst fn get_Version() -> __il::Gc<crate::System::Version>;
            inst fn set_Content(value: __il::Gc<crate::System::Net::Http::HttpContent>);
            inst fn set_ReasonPhrase(value: __il::Gc<__il::Il2CppString>);
            inst fn set_RequestMessage(value: __il::Gc<crate::System::Net::Http::HttpRequestMessage>);
            inst fn set_StatusCode(value: crate::System::Net::HttpStatusCode);
        }
    }
}
