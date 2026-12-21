use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpWebRequest")]
cordl_type! {
    #[il2cpp("System.Net", "HttpWebRequest", feature = "System+Net+HttpWebRequest")]
    class HttpWebRequest: crate::System::Net::WebRequest {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub requestUri: __il::Gc<crate::System::Uri>,
            pub actualUri: __il::Gc<crate::System::Uri>,
            pub hostChanged: bool,
            pub allowAutoRedirect: bool,
            pub allowBuffering: bool,
            pub certificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>,
            pub connectionGroup: __il::Gc<__il::Il2CppString>,
            pub haveContentLength: bool,
            pub contentLength: i64,
            pub continueDelegate: __il::Gc<crate::System::Net::HttpContinueDelegate>,
            pub cookieContainer: __il::Gc<crate::System::Net::CookieContainer>,
            pub credentials: __il::Gc<crate::System::Net::ICredentials>,
            pub haveResponse: bool,
            pub requestSent: bool,
            pub webHeaders: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub keepAlive: bool,
            pub maxAutoRedirect: i32,
            pub mediaType: __il::Gc<__il::Il2CppString>,
            pub method: __il::Gc<__il::Il2CppString>,
            pub initialMethod: __il::Gc<__il::Il2CppString>,
            pub pipelined: bool,
            pub preAuthenticate: bool,
            pub usedPreAuth: bool,
            pub version: __il::Gc<crate::System::Version>,
            pub force_version: bool,
            pub actualVersion: __il::Gc<crate::System::Version>,
            pub proxy: __il::Gc<crate::System::Net::IWebProxy>,
            pub sendChunked: bool,
            pub servicePoint: __il::Gc<crate::System::Net::ServicePoint>,
            pub timeout: i32,
            pub continueTimeout: i32,
            pub writeStream: __il::Gc<crate::System::Net::WebRequestStream>,
            pub webResponse: __il::Gc<crate::System::Net::HttpWebResponse>,
            pub responseTask: __il::Gc<crate::System::Net::WebCompletionSource>,
            pub currentOperation: __il::Gc<crate::System::Net::WebOperation>,
            pub aborted: i32,
            pub gotRequestStream: bool,
            pub redirects: i32,
            pub expectContinue: bool,
            pub getResponseCalled: bool,
            pub locker: __il::Gc<__il::Il2CppObject>,
            pub finished_reading: bool,
            pub auto_decomp: crate::System::Net::DecompressionMethods,
            pub readWriteTimeout: i32,
            pub tlsProvider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>,
            pub tlsSettings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>,
            pub certValidationCallback: __il::Gc<crate::System::Net::ServerCertValidationCallback>,
            pub hostHasPort: bool,
            pub hostUri: __il::Gc<crate::System::Uri>,
            pub auth_state: crate::System::Net::HttpWebRequest_AuthorizationState,
            pub proxy_auth_state: crate::System::Net::HttpWebRequest_AuthorizationState,
            pub ResendContentFactory: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::IO::Stream>, __il::Gc<crate::System::Threading::Tasks::Task>>>,
            pub _ThrowOnError_k__BackingField: bool,
            pub unsafe_auth_blah: bool,
        }
        types {
            #[cfg(feature = "System+Net+HttpWebRequest+AuthorizationState")]
            pub AuthorizationState = crate::System::Net::HttpWebRequest_AuthorizationState;
            #[cfg(feature = "System+Net+HttpWebRequest+NtlmAuthState")]
            pub NtlmAuthState = crate::System::Net::HttpWebRequest_NtlmAuthState;
            #[cfg(feature = "System+Net+HttpWebRequest+__GetRewriteHandler_b__271_0_d")]
            pub __GetRewriteHandler_b__271_0_d = crate::System::Net::HttpWebRequest___GetRewriteHandler_b__271_0_d;
        }
        methods {
            virtual(31) fn Abort();
            virtual(27) fn BeginGetRequestStream(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(25) fn BeginGetResponse(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn CheckAuthorization(response: __il::Gc<crate::System::Net::WebResponse>, code: crate::System::Net::HttpStatusCode) -> bool;
            inst fn CheckFinalStatus(response: __il::Gc<crate::System::Net::HttpWebResponse>) -> crate::System::ValueTuple_4<bool, bool, __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::BufferOffsetSize>>>, __il::Gc<crate::System::Net::WebException>>;
            inst fn CheckRequestStarted();
            static fn CreateRequestAbortedException() -> __il::Gc<crate::System::Net::WebException>;
            inst fn DoContinueDelegate(statusCode: i32, headers: __il::Gc<crate::System::Net::WebHeaderCollection>);
            inst fn DoPreAuthenticate();
            virtual(28) fn EndGetRequestStream(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::IO::Stream>;
            virtual(26) fn EndGetResponse(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Net::WebResponse>;
            static fn FlattenException(e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception>;
            inst fn GetHeaders() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetRequestHeaders() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(29) fn GetRequestStreamAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            virtual(24) fn GetResponse() -> __il::Gc<crate::System::Net::WebResponse>;
            inst fn GetResponseFromData(stream: __il::Gc<crate::System::Net::WebResponseStream>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::ValueTuple_5<__il::Gc<crate::System::Net::HttpWebResponse>, bool, bool, __il::Gc<crate::System::Net::BufferOffsetSize>, __il::Gc<crate::System::Net::WebOperation>>>>;
            inst fn GetRewriteHandler(response: __il::Gc<crate::System::Net::HttpWebResponse>, redirect: bool) -> crate::System::ValueTuple_2<__il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::BufferOffsetSize>>>, __il::Gc<crate::System::Net::WebException>>;
            inst fn GetServicePoint() -> __il::Gc<crate::System::Net::ServicePoint>;
            inst fn GetWebException_Exception0(e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Net::WebException> = "GetWebException";
            static fn GetWebException__cordl_bool1(e: __il::Gc<crate::System::Exception>, aborted: bool) -> __il::Gc<crate::System::Net::WebException> = "GetWebException";
            inst fn HandleNtlmAuth(stream: __il::Gc<crate::System::Net::WebResponseStream>, response: __il::Gc<crate::System::Net::HttpWebResponse>, writeBuffer: __il::Gc<crate::System::Net::BufferOffsetSize>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::ValueTuple_2<__il::Gc<crate::System::Net::WebOperation>, bool>;
            inst fn MyGetRequestStreamAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            inst fn MyGetResponseAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::HttpWebResponse>>>;
            ctor fn New_3();
            ctor fn New_SerializationInfo_StreamingContext2(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Uri0(uri: __il::Gc<crate::System::Uri>);
            ctor fn New_Uri_MobileTlsProvider_MonoTlsSettings1(uri: __il::Gc<crate::System::Uri>, tlsProvider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>);
            inst fn Redirect(code: crate::System::Net::HttpStatusCode, response: __il::Gc<crate::System::Net::WebResponse>) -> bool;
            inst fn ResetAuthorization();
            inst fn RewriteRedirectToGet();
            static fn RunWithTimeoutWorker<T>(workerTask: __il::Gc<crate::System::Threading::Tasks::Task_1<T>>, timeout: i32, abort: __il::Gc<crate::System::Action>, aborted: __il::Gc<crate::System::Func_1<bool>>, cts: __il::Gc<crate::System::Threading::CancellationTokenSource>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>>;
            inst fn RunWithTimeout_Func_2_1<T>(func: __il::Gc<crate::System::Func_2<crate::System::Threading::CancellationToken, __il::Gc<crate::System::Threading::Tasks::Task_1<T>>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "RunWithTimeout";
            static fn RunWithTimeout_i32_Action_Func_1_CancellationToken0<T>(func: __il::Gc<crate::System::Func_2<crate::System::Threading::CancellationToken, __il::Gc<crate::System::Threading::Tasks::Task_1<T>>>>, timeout: i32, abort: __il::Gc<crate::System::Action>, aborted: __il::Gc<crate::System::Func_1<bool>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>> = "RunWithTimeout";
            inst fn SendRequest(redirecting: bool, writeBuffer: __il::Gc<crate::System::Net::BufferOffsetSize>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Net::WebOperation>;
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn TryGetHostUri(hostName: __il::Gc<__il::Il2CppString>, hostUri: __il::ByRefMut<__il::Gc<crate::System::Uri>>) -> bool;
            inst fn _GetRewriteHandler_b__271_0() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::BufferOffsetSize>>> = "<GetRewriteHandler>b__271_0";
            inst fn _RunWithTimeout_b__242_0<T>() -> bool = "<RunWithTimeout>b__242_0";
            inst fn _ctor_3() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_Uri0(uri: __il::Gc<crate::System::Uri>) = ".ctor";
            inst fn _ctor_Uri_MobileTlsProvider_MonoTlsSettings1(uri: __il::Gc<crate::System::Uri>, tlsProvider: __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>, settings: __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>) = ".ctor";
            inst fn get_Aborted() -> bool;
            inst fn get_Address() -> __il::Gc<crate::System::Uri>;
            virtual(33) fn get_AllowWriteStreamBuffering() -> bool;
            inst fn get_AuthUri() -> __il::Gc<crate::System::Uri>;
            inst fn get_AutomaticDecompression() -> crate::System::Net::DecompressionMethods;
            inst fn get_ClientCertificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>;
            virtual(14) fn get_ContentLength() -> i64;
            virtual(16) fn get_Credentials() -> __il::Gc<crate::System::Net::ICredentials>;
            static fn get_DefaultMaximumErrorResponseLength() -> i32;
            static fn get_DefaultMaximumResponseHeadersLength() -> i32;
            inst fn get_ExpectContinue() -> bool;
            virtual(13) fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            inst fn get_Host() -> __il::Gc<__il::Il2CppString>;
            inst fn get_InternalAllowBuffering() -> bool;
            inst fn get_KeepAlive() -> bool;
            virtual(9) fn get_Method() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MethodWithBuffer() -> bool;
            inst fn get_ProtocolVersion() -> __il::Gc<crate::System::Version>;
            virtual(19) fn get_Proxy() -> __il::Gc<crate::System::Net::IWebProxy>;
            inst fn get_ProxyQuery() -> bool;
            inst fn get_ReadWriteTimeout() -> i32;
            virtual(11) fn get_RequestUri() -> __il::Gc<crate::System::Uri>;
            inst fn get_SendChunked() -> bool;
            inst fn get_ServerCertValidationCallback() -> __il::Gc<crate::System::Net::ServerCertValidationCallback>;
            inst fn get_ServerCertificateValidationCallback() -> __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>;
            inst fn get_ServicePoint() -> __il::Gc<crate::System::Net::ServicePoint>;
            inst fn get_ServicePointNoLock() -> __il::Gc<crate::System::Net::ServicePoint>;
            inst fn get_ThrowOnError() -> bool;
            virtual(22) fn get_Timeout() -> i32;
            inst fn get_TlsProvider() -> __il::Gc<crate::Mono::Net::Security::MobileTlsProvider>;
            inst fn get_TlsSettings() -> __il::Gc<crate::Mono::Security::Interface::MonoTlsSettings>;
            inst fn get_TransferEncoding() -> __il::Gc<__il::Il2CppString>;
            inst fn get_UnsafeAuthenticatedConnectionSharing() -> bool;
            virtual(18) fn get_UseDefaultCredentials() -> bool;
            virtual(32) fn set_AllowAutoRedirect(value: bool);
            virtual(34) fn set_AllowWriteStreamBuffering(value: bool);
            inst fn set_AutomaticDecompression(value: crate::System::Net::DecompressionMethods);
            virtual(12) fn set_ConnectionGroupName(value: __il::Gc<__il::Il2CppString>);
            virtual(15) fn set_ContentLength(value: i64);
            virtual(35) fn set_CookieContainer(value: __il::Gc<crate::System::Net::CookieContainer>);
            virtual(17) fn set_Credentials(value: __il::Gc<crate::System::Net::ICredentials>);
            inst fn set_ExpectContinue(value: bool);
            inst fn set_FinishedReading(value: bool);
            inst fn set_Host(value: __il::Gc<__il::Il2CppString>);
            inst fn set_InternalContentLength(value: i64);
            inst fn set_KeepAlive(value: bool);
            inst fn set_MaximumAutomaticRedirections(value: i32);
            virtual(10) fn set_Method(value: __il::Gc<__il::Il2CppString>);
            virtual(21) fn set_PreAuthenticate(value: bool);
            inst fn set_ProtocolVersion(value: __il::Gc<crate::System::Version>);
            virtual(20) fn set_Proxy(value: __il::Gc<crate::System::Net::IWebProxy>);
            inst fn set_SendChunked(value: bool);
            inst fn set_ServerCertificateValidationCallback(value: __il::Gc<crate::System::Net::Security::RemoteCertificateValidationCallback>);
            inst fn set_ThrowOnError(value: bool);
            virtual(23) fn set_Timeout(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+HttpWebRequest+AuthorizationState")]
cordl_type! {
    #[il2cpp("System.Net", "HttpWebRequest/AuthorizationState", feature = "System+Net+HttpWebRequest+AuthorizationState")]
    struct HttpWebRequest_AuthorizationState {
        fields {
            pub request: __il::Gc<crate::System::Net::HttpWebRequest>,
            pub isProxy: bool,
            pub isCompleted: bool,
            pub ntlm_auth_state: crate::System::Net::HttpWebRequest_NtlmAuthState,
        }
        methods {
            inst fn CheckAuthorization(response: __il::Gc<crate::System::Net::WebResponse>, code: crate::System::Net::HttpStatusCode) -> bool;
            inst fn Reset();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(request: __il::Gc<crate::System::Net::HttpWebRequest>, isProxy: bool) = ".ctor";
            inst fn get_IsCompleted() -> bool;
            inst fn get_IsNtlmAuthenticated() -> bool;
            inst fn get_NtlmAuthState() -> crate::System::Net::HttpWebRequest_NtlmAuthState;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+HttpWebRequest+NtlmAuthState")]
cordl_type! {
    #[il2cpp("System.Net", "HttpWebRequest/NtlmAuthState")]
    enum HttpWebRequest_NtlmAuthState: i32 {
        Challenge = 1i32,
        None = 0i32,
        Response = 2i32,
    }
}
#[cfg(feature = "cordl_class_System+Net+HttpWebRequest+__GetRewriteHandler_b__271_0_d")]
cordl_type! {
    #[il2cpp("System.Net", "HttpWebRequest/<<GetRewriteHandler>b__271_0>d", feature = "System+Net+HttpWebRequest+__GetRewriteHandler_b__271_0_d")]
    struct HttpWebRequest___GetRewriteHandler_b__271_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder_1<__il::Gc<crate::System::Net::BufferOffsetSize>>,
            pub __4__this: __il::Gc<crate::System::Net::HttpWebRequest>,
            pub _ms_5__2: __il::Gc<crate::System::IO::MemoryStream>,
            pub __u__1: crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_ConfiguredTaskAwaiter,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
