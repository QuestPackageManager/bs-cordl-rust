use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+HttpMessageInvoker")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpMessageInvoker", feature = "System+Net+Http+HttpMessageInvoker")]
    class HttpMessageInvoker: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub handler: __il::Gc<crate::System::Net::Http::HttpMessageHandler>,
            pub disposeHandler: bool,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New(handler: __il::Gc<crate::System::Net::Http::HttpMessageHandler>, disposeHandler: bool);
            virtual(6) fn SendAsync(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            inst fn _ctor(handler: __il::Gc<crate::System::Net::Http::HttpMessageHandler>, disposeHandler: bool) = ".ctor";
        }
    }
}
