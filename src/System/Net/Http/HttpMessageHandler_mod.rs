use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+HttpMessageHandler")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpMessageHandler", feature = "System+Net+Http+HttpMessageHandler")]
    class HttpMessageHandler: __il::Il2CppObject, contract = HttpMessageHandler_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            abstract(6) fn SendAsync(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
