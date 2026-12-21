use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HttpResponseHeaders")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HttpResponseHeaders", feature = "System+Net+Http+Headers+HttpResponseHeaders")]
    class HttpResponseHeaders: crate::System::Net::Http::Headers::HttpHeaders {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
