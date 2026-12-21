use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+HttpClient")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpClient", feature = "System+Net+Http+HttpClient")]
    class HttpClient: crate::System::Net::Http::HttpMessageInvoker {
        fields {
            pub base_address: __il::Gc<crate::System::Uri>,
            pub cts: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub disposed: bool,
            pub headers: __il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>,
            pub buffer_size: i64,
            pub timeout: crate::System::TimeSpan,
        }
        methods {
            virtual(5) fn Dispose(disposing: bool);
            inst fn GetAsync(requestUri: __il::Gc<crate::System::Uri>, completionOption: crate::System::Net::Http::HttpCompletionOption) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            inst fn GetStringAsync(requestUri: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New_0();
            ctor fn New_HttpMessageHandler1(handler: __il::Gc<crate::System::Net::Http::HttpMessageHandler>);
            ctor fn New_HttpMessageHandler__cordl_bool2(handler: __il::Gc<crate::System::Net::Http::HttpMessageHandler>, disposeHandler: bool);
            inst fn PostAsync(requestUri: __il::Gc<crate::System::Uri>, content: __il::Gc<crate::System::Net::Http::HttpContent>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            inst fn SendAsyncWorker(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, completionOption: crate::System::Net::Http::HttpCompletionOption, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            virtual(6) fn SendAsync_CancellationToken1(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>> = "SendAsync";
            inst fn SendAsync_HttpCompletionOption0(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, completionOption: crate::System::Net::Http::HttpCompletionOption) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>> = "SendAsync";
            inst fn SendAsync_HttpCompletionOption_CancellationToken2(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, completionOption: crate::System::Net::Http::HttpCompletionOption, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>> = "SendAsync";
            inst fn __n__0(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>> = "<>n__0";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_HttpMessageHandler1(handler: __il::Gc<crate::System::Net::Http::HttpMessageHandler>) = ".ctor";
            inst fn _ctor_HttpMessageHandler__cordl_bool2(handler: __il::Gc<crate::System::Net::Http::HttpMessageHandler>, disposeHandler: bool) = ".ctor";
            inst fn get_DefaultRequestHeaders() -> __il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>;
            inst fn get_MaxResponseContentBufferSize() -> i64;
            inst fn set_Timeout(value: crate::System::TimeSpan);
        }
    }
}
