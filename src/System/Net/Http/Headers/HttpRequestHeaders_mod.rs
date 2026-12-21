use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HttpRequestHeaders")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HttpRequestHeaders", feature = "System+Net+Http+Headers+HttpRequestHeaders")]
    class HttpRequestHeaders: crate::System::Net::Http::Headers::HttpHeaders {
        fields {
            pub expectContinue: crate::System::Nullable_1<bool>,
        }
        methods {
            inst fn AddHeaders(headers: __il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Accept() -> __il::Gc<crate::System::Net::Http::Headers::HttpHeaderValueCollection_1<__il::Gc<crate::System::Net::Http::Headers::MediaTypeWithQualityHeaderValue>>>;
            inst fn get_Connection() -> __il::Gc<crate::System::Net::Http::Headers::HttpHeaderValueCollection_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_ConnectionClose() -> crate::System::Nullable_1<bool>;
            inst fn get_ExpectContinue() -> crate::System::Nullable_1<bool>;
            inst fn get_Host() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TransferEncoding() -> __il::Gc<crate::System::Net::Http::Headers::HttpHeaderValueCollection_1<__il::Gc<crate::System::Net::Http::Headers::TransferCodingHeaderValue>>>;
            inst fn get_TransferEncodingChunked() -> crate::System::Nullable_1<bool>;
            inst fn set_Authorization(value: __il::Gc<crate::System::Net::Http::Headers::AuthenticationHeaderValue>);
        }
    }
}
