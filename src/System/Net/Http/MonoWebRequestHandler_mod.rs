use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+MonoWebRequestHandler")]
cordl_type! {
    #[il2cpp("System.Net.Http", "MonoWebRequestHandler", feature = "System+Net+Http+MonoWebRequestHandler")]
    class MonoWebRequestHandler: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::System::Net::Http::IMonoHttpClientHandler,
        }
        fields {
            pub allowAutoRedirect: bool,
            pub automaticDecompression: crate::System::Net::DecompressionMethods,
            pub cookieContainer: __il::Gc<crate::System::Net::CookieContainer>,
            pub credentials: __il::Gc<crate::System::Net::ICredentials>,
            pub maxAutomaticRedirections: i32,
            pub maxRequestContentBufferSize: i64,
            pub preAuthenticate: bool,
            pub proxy: __il::Gc<crate::System::Net::IWebProxy>,
            pub useCookies: bool,
            pub useProxy: bool,
            pub sslOptions: __il::Gc<crate::System::Net::Security::SslClientAuthenticationOptions>,
            pub allowPipelining: bool,
            pub cachePolicy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>,
            pub authenticationLevel: crate::System::Net::Security::AuthenticationLevel,
            pub continueTimeout: crate::System::TimeSpan,
            pub impersonationLevel: crate::System::Security::Principal::TokenImpersonationLevel,
            pub maxResponseHeadersLength: i32,
            pub readWriteTimeout: i32,
            pub serverCertificateValidationCallback: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>,
            pub unsafeAuthenticatedConnectionSharing: bool,
            pub sentRequest: bool,
            pub connectionGroupName: __il::Gc<__il::Il2CppString>,
            pub timeout: crate::System::Nullable_1<crate::System::TimeSpan>,
            pub disposed: bool,
        }
        methods {
            inst fn CreateResponseMessage(wr: __il::Gc<crate::System::Net::HttpWebResponse>, requestMessage: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Net::Http::HttpResponseMessage>;
            virtual(14) fn CreateWebRequest(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>) -> __il::Gc<crate::System::Net::HttpWebRequest>;
            inst fn Dispose_0() = "Dispose";
            virtual(13) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EnsureModifiability();
            inst fn GetConnectionKeepAlive(headers: __il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>) -> bool;
            static fn MethodHasBody(method: __il::Gc<crate::System::Net::Http::HttpMethod>) -> bool;
            ctor fn New();
            inst fn SendAsync(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            inst fn System_Net_Http_IMonoHttpClientHandler_SetWebRequestTimeout(timeout: crate::System::TimeSpan) = "System.Net.Http.IMonoHttpClientHandler.SetWebRequestTimeout";
            inst fn _CreateWebRequest_b__96_0(t: __il::Gc<__il::Il2CppString>, lc: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>, rc: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, ai: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate> = "<CreateWebRequest>b__96_0";
            inst fn _ctor() = ".ctor";
            inst fn get_CookieContainer() -> __il::Gc<crate::System::Net::CookieContainer>;
            inst fn get_MaxRequestContentBufferSize() -> i64;
            inst fn get_SslOptions() -> __il::Gc<crate::System::Net::Security::SslClientAuthenticationOptions>;
            inst fn set_AllowAutoRedirect(value: bool);
            inst fn set_SslOptions(value: __il::Gc<crate::System::Net::Security::SslClientAuthenticationOptions>);
            inst fn set_UseProxy(value: bool);
        }
    }
}
