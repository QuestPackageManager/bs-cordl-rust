use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+HttpRequestMessage")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpRequestMessage", feature = "System+Net+Http+HttpRequestMessage")]
    class HttpRequestMessage: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub headers: __il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>,
            pub method: __il::Gc<crate::System::Net::Http::HttpMethod>,
            pub version: __il::Gc<crate::System::Version>,
            pub uri: __il::Gc<crate::System::Uri>,
            pub is_used: bool,
            pub disposed: bool,
            pub _Content_k__BackingField: __il::Gc<crate::System::Net::Http::HttpContent>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn IsAllowedAbsoluteUri(uri: __il::Gc<crate::System::Uri>) -> bool;
            ctor fn New_0();
            ctor fn New_HttpMethod_Uri1(method: __il::Gc<crate::System::Net::Http::HttpMethod>, requestUri: __il::Gc<crate::System::Uri>);
            inst fn SetIsUsed() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_HttpMethod_Uri1(method: __il::Gc<crate::System::Net::Http::HttpMethod>, requestUri: __il::Gc<crate::System::Uri>) = ".ctor";
            inst fn get_Content() -> __il::Gc<crate::System::Net::Http::HttpContent>;
            inst fn get_Headers() -> __il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>;
            inst fn get_Method() -> __il::Gc<crate::System::Net::Http::HttpMethod>;
            inst fn get_RequestUri() -> __il::Gc<crate::System::Uri>;
            inst fn get_Version() -> __il::Gc<crate::System::Version>;
            inst fn set_Content(value: __il::Gc<crate::System::Net::Http::HttpContent>);
            inst fn set_Method(value: __il::Gc<crate::System::Net::Http::HttpMethod>);
            inst fn set_RequestUri(value: __il::Gc<crate::System::Uri>);
        }
    }
}
