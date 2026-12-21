use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+HttpRequestManager")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "HttpRequestManager", feature = "OculusStudios+GraphQL+Client+HttpRequestManager")]
    class HttpRequestManager: __il::Il2CppObject {
        fields {
            pub _sessionConfig: crate::OculusStudios::GraphQL::Client::HttpRequestManager_SessionConfig,
        }
        consts {
            FAST_FALLBACK_TEST_HOST: &'static str = "graph.facebook.com";
            FAST_FALLBACK_TEST_PORT: i32 = 443i32;
            FAST_FALLBACK_TEST_THRESHOLD_MS: i32 = 200i32;
            FAST_FALLBACK_TEST_WAIT_INTERVAL_MS: i32 = 200i32;
        }
        types {
            #[cfg(feature = "OculusStudios+GraphQL+Client+HttpRequestManager+ByteArrayResultCallback")]
            pub ByteArrayResultCallback = crate::OculusStudios::GraphQL::Client::HttpRequestManager_ByteArrayResultCallback;
            #[cfg(feature = "OculusStudios+GraphQL+Client+HttpRequestManager+GlobalConfig")]
            pub GlobalConfig = crate::OculusStudios::GraphQL::Client::HttpRequestManager_GlobalConfig;
            #[cfg(feature = "OculusStudios+GraphQL+Client+HttpRequestManager+SessionConfig")]
            pub SessionConfig = crate::OculusStudios::GraphQL::Client::HttpRequestManager_SessionConfig;
            #[cfg(feature = "OculusStudios+GraphQL+Client+HttpRequestManager+fastFallbackState")]
            pub fastFallbackState = crate::OculusStudios::GraphQL::Client::HttpRequestManager_fastFallbackState;
        }
        methods {
            static fn BindTo(servicePoint: __il::Gc<crate::System::Net::ServicePoint>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, retryCount: i32) -> __il::Gc<crate::System::Net::IPEndPoint>;
            static fn CheckAndConsiderFastFallbackAsync(uri: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn CheckFastFallbackAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn CheckFastFallbackNoWait();
            static fn ConsiderFastFallback(uri: __il::Gc<crate::System::Uri>);
            inst fn CreateByteArrayRequest(method: __il::Gc<crate::System::Net::Http::HttpMethod>, uri: __il::Gc<crate::System::Uri>, accept: __il::Gc<__il::Il2CppString>, contentType: __il::Gc<__il::Il2CppString>, content: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Net::Http::HttpRequestMessage>;
            static fn CreateHttpClient();
            inst fn CreateRequest(method: __il::Gc<crate::System::Net::Http::HttpMethod>, uri: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Net::Http::HttpRequestMessage>;
            static fn MyCertHandler(sender: __il::Gc<__il::Il2CppObject>, certificate: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>, chain: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Chain>, error: crate::System::Net::Security::SslPolicyErrors) -> bool;
            ctor fn New_0();
            ctor fn New_HttpMessageHandler2(handler: __il::Gc<crate::System::Net::Http::HttpMessageHandler>);
            ctor fn New_HttpRequestManager_SessionConfig1(config: crate::OculusStudios::GraphQL::Client::HttpRequestManager_SessionConfig);
            inst fn OpenPersistentStream(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            static fn ResetFastFallback();
            inst fn SendAsync(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            inst fn SendAsyncInternal(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::Http::HttpResponseMessage>>>;
            inst fn SendAsyncReceiveByteArray(request: __il::Gc<crate::System::Net::Http::HttpRequestMessage>, callback: __il::Gc<crate::OculusStudios::GraphQL::Client::HttpRequestManager_ByteArrayResultCallback>);
            static fn SetQueryTimeout(timeout: crate::System::TimeSpan);
            static fn UpdateGlobalConfig(config: crate::OculusStudios::GraphQL::Client::HttpRequestManager_GlobalConfig);
            inst fn UpdateSessionConfig(config: crate::OculusStudios::GraphQL::Client::HttpRequestManager_SessionConfig);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_HttpMessageHandler2(handler: __il::Gc<crate::System::Net::Http::HttpMessageHandler>) = ".ctor";
            inst fn _ctor_HttpRequestManager_SessionConfig1(config: crate::OculusStudios::GraphQL::Client::HttpRequestManager_SessionConfig) = ".ctor";
            static fn get_currentFastFallbackState() -> crate::OculusStudios::GraphQL::Client::HttpRequestManager_fastFallbackState;
            static fn get_fastFallbackChecked() -> bool;
            static fn get_globalConfig() -> crate::OculusStudios::GraphQL::Client::HttpRequestManager_GlobalConfig;
            inst fn get_sessionConfig() -> crate::OculusStudios::GraphQL::Client::HttpRequestManager_SessionConfig;
        }
    }
}
#[cfg(
    feature = "cordl_class_OculusStudios+GraphQL+Client+HttpRequestManager+ByteArrayResultCallback"
)]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "HttpRequestManager/ByteArrayResultCallback", feature = "OculusStudios+GraphQL+Client+HttpRequestManager+ByteArrayResultCallback")]
    class HttpRequestManager_ByteArrayResultCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(result: __il::Gc<__il::Il2CppArray<u8>>, statusCode: crate::System::Net::HttpStatusCode, reasonPhrase: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(result: __il::Gc<__il::Il2CppArray<u8>>, statusCode: crate::System::Net::HttpStatusCode, reasonPhrase: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+HttpRequestManager+GlobalConfig")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "HttpRequestManager/GlobalConfig", feature = "OculusStudios+GraphQL+Client+HttpRequestManager+GlobalConfig")]
    struct HttpRequestManager_GlobalConfig {
        fields {
            pub connectionLimit: i32,
            pub defaultRequestTimeout: crate::System::TimeSpan,
            pub forceIPV6: bool,
        }
    }
}
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+HttpRequestManager+SessionConfig")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "HttpRequestManager/SessionConfig", feature = "OculusStudios+GraphQL+Client+HttpRequestManager+SessionConfig")]
    struct HttpRequestManager_SessionConfig {
        fields {
            pub baseAddress: __il::Gc<crate::System::Uri>,
            pub requestTimeout: crate::System::TimeSpan,
        }
    }
}
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+HttpRequestManager+fastFallbackState")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "HttpRequestManager/fastFallbackState")]
    enum HttpRequestManager_fastFallbackState: i32 {
        CHECKING = 1i32,
        ERROR_DNS = 7i32,
        IPV4 = 6i32,
        NEEDS_CHECK = 0i32,
        NOT_REQUIRED_DNS_ONLY_IPV4 = 3i32,
        NOT_REQUIRED_DNS_ONLY_IPV6 = 4i32,
        NOT_REQUIRED_IPV6_OK = 2i32,
        NOT_REQUIRED_NO_IPV6 = 5i32,
    }
}
