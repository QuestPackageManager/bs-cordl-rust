use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HttpContentHeaders")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HttpContentHeaders", feature = "System+Net+Http+Headers+HttpContentHeaders")]
    class HttpContentHeaders: crate::System::Net::Http::Headers::HttpHeaders {
        fields {
            pub content: __il::Gc<crate::System::Net::Http::HttpContent>,
        }
        methods {
            ctor fn New(content: __il::Gc<crate::System::Net::Http::HttpContent>);
            inst fn _ctor(content: __il::Gc<crate::System::Net::Http::HttpContent>) = ".ctor";
            inst fn get_ContentDisposition() -> __il::Gc<crate::System::Net::Http::Headers::ContentDispositionHeaderValue>;
            inst fn get_ContentLength() -> crate::System::Nullable_1<i64>;
            inst fn get_ContentType() -> __il::Gc<crate::System::Net::Http::Headers::MediaTypeHeaderValue>;
            inst fn set_ContentDisposition(value: __il::Gc<crate::System::Net::Http::Headers::ContentDispositionHeaderValue>);
            inst fn set_ContentLength(value: crate::System::Nullable_1<i64>);
            inst fn set_ContentType(value: __il::Gc<crate::System::Net::Http::Headers::MediaTypeHeaderValue>);
        }
    }
}
