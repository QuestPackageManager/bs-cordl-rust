use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+IMonoHttpClientHandler")]
cordl_type! {
    #[il2cpp("System.Net.Http", "IMonoHttpClientHandler", feature = "System+Net+Http+IMonoHttpClientHandler")]
    interface IMonoHttpClientHandler, contract = IMonoHttpClientHandler_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(4) fn SendAsync(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            virtual(5) fn SetWebRequestTimeout(timeout: crate::System::TimeSpan);
            virtual(0) fn get_SslOptions() -> __il::Gc<crate::System::Net::Security::SslClientAuthenticationOptions>;
            virtual(3) fn set_AllowAutoRedirect(value: bool);
            virtual(1) fn set_SslOptions(value: __il::Gc<crate::System::Net::Security::SslClientAuthenticationOptions>);
            virtual(2) fn set_UseProxy(value: bool);
        }
    }
}
