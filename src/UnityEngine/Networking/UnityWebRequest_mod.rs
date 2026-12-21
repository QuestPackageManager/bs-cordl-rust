use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+UnityWebRequest")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UnityWebRequest", feature = "UnityEngine+Networking+UnityWebRequest")]
    class UnityWebRequest: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_DownloadHandler: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>,
            pub m_UploadHandler: __il::Gc<crate::UnityEngine::Networking::UploadHandler>,
            pub m_CertificateHandler: __il::Gc<crate::UnityEngine::Networking::CertificateHandler>,
            pub m_Uri: __il::Gc<crate::System::Uri>,
            pub _disposeCertificateHandlerOnDispose_k__BackingField: bool,
            pub _disposeDownloadHandlerOnDispose_k__BackingField: bool,
            pub _disposeUploadHandlerOnDispose_k__BackingField: bool,
        }
        consts {
            kHttpVerbCREATE: &'static str = "CREATE";
            kHttpVerbDELETE: &'static str = "DELETE";
            kHttpVerbGET: &'static str = "GET";
            kHttpVerbHEAD: &'static str = "HEAD";
            kHttpVerbPOST: &'static str = "POST";
            kHttpVerbPUT: &'static str = "PUT";
        }
        types {
            #[cfg(feature = "UnityEngine+Networking+UnityWebRequest+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Networking::UnityWebRequest_BindingsMarshaller;
            #[cfg(feature = "UnityEngine+Networking+UnityWebRequest+Result")]
            pub Result = crate::UnityEngine::Networking::UnityWebRequest_Result;
            #[cfg(feature = "UnityEngine+Networking+UnityWebRequest+UnityWebRequestError")]
            pub UnityWebRequestError = crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            #[cfg(feature = "UnityEngine+Networking+UnityWebRequest+UnityWebRequestMethod")]
            pub UnityWebRequestMethod = crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestMethod;
        }
        methods {
            inst fn Abort();
            static fn Abort_Injected(_unity_self: crate::System::IntPtr);
            inst fn BeginWebRequest() -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>;
            static fn BeginWebRequest_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn Create() -> crate::System::IntPtr;
            inst fn Dispose();
            inst fn DisposeHandlers();
            virtual(1) fn Finalize();
            static fn Get(uri: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>;
            inst fn GetCustomMethod() -> __il::Gc<__il::Il2CppString>;
            static fn GetCustomMethod_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn GetError() -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            static fn GetError_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            static fn GetHTTPStatusString(responseCode: i64) -> __il::Gc<__il::Il2CppString>;
            static fn GetHTTPStatusString_Injected(responseCode: i64, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn GetMethod() -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestMethod;
            static fn GetMethod_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestMethod;
            inst fn GetResponseHeader(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetResponseHeader_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn GetUrl() -> __il::Gc<__il::Il2CppString>;
            static fn GetUrl_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetWebErrorString(err: crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError) -> __il::Gc<__il::Il2CppString>;
            static fn GetWebErrorString_Injected(err: crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn InternalDestroy();
            inst fn InternalSetCustomMethod(customMethodName: __il::Gc<__il::Il2CppString>);
            inst fn InternalSetDefaults();
            inst fn InternalSetMethod(methodType: crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestMethod);
            inst fn InternalSetRequestHeader(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            static fn InternalSetRequestHeader_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            inst fn InternalSetUrl(url: __il::Gc<__il::Il2CppString>);
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppString1(url: __il::Gc<__il::Il2CppString>, method: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString_DownloadHandler_UploadHandler2(url: __il::Gc<__il::Il2CppString>, method: __il::Gc<__il::Il2CppString>, downloadHandler: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>, uploadHandler: __il::Gc<crate::UnityEngine::Networking::UploadHandler>);
            ctor fn New_Uri_Il2CppString_DownloadHandler_UploadHandler3(uri: __il::Gc<crate::System::Uri>, method: __il::Gc<__il::Il2CppString>, downloadHandler: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>, uploadHandler: __il::Gc<crate::UnityEngine::Networking::UploadHandler>);
            inst fn Release();
            static fn Release_Injected(_unity_self: crate::System::IntPtr);
            inst fn SendWebRequest() -> __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>;
            inst fn SetCertificateHandler(ch: __il::Gc<crate::UnityEngine::Networking::CertificateHandler>) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            static fn SetCertificateHandler_Injected(_unity_self: crate::System::IntPtr, ch: crate::System::IntPtr) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            inst fn SetCustomMethod(customMethodName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            static fn SetCustomMethod_Injected(_unity_self: crate::System::IntPtr, customMethodName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            inst fn SetDownloadHandler(dh: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            static fn SetDownloadHandler_Injected(_unity_self: crate::System::IntPtr, dh: crate::System::IntPtr) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            inst fn SetMethod(methodType: crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestMethod) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            static fn SetMethod_Injected(_unity_self: crate::System::IntPtr, methodType: crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestMethod) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            inst fn SetRedirectLimitFromScripting(limit: i32);
            static fn SetRedirectLimitFromScripting_Injected(_unity_self: crate::System::IntPtr, limit: i32);
            inst fn SetRequestHeader(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            inst fn SetTimeoutMsec(timeout: i32) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            static fn SetTimeoutMsec_Injected(_unity_self: crate::System::IntPtr, timeout: i32) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            inst fn SetUploadHandler(uh: __il::Gc<crate::UnityEngine::Networking::UploadHandler>) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            static fn SetUploadHandler_Injected(_unity_self: crate::System::IntPtr, uh: crate::System::IntPtr) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            inst fn SetUrl(url: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            static fn SetUrl_Injected(_unity_self: crate::System::IntPtr, url: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::UnityEngine::Networking::UnityWebRequest_UnityWebRequestError;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString1(url: __il::Gc<__il::Il2CppString>, method: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_DownloadHandler_UploadHandler2(url: __il::Gc<__il::Il2CppString>, method: __il::Gc<__il::Il2CppString>, downloadHandler: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>, uploadHandler: __il::Gc<crate::UnityEngine::Networking::UploadHandler>) = ".ctor";
            inst fn _ctor_Uri_Il2CppString_DownloadHandler_UploadHandler3(uri: __il::Gc<crate::System::Uri>, method: __il::Gc<__il::Il2CppString>, downloadHandler: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>, uploadHandler: __il::Gc<crate::UnityEngine::Networking::UploadHandler>) = ".ctor";
            inst fn get_certificateHandler() -> __il::Gc<crate::UnityEngine::Networking::CertificateHandler>;
            inst fn get_disposeCertificateHandlerOnDispose() -> bool;
            inst fn get_disposeDownloadHandlerOnDispose() -> bool;
            inst fn get_disposeUploadHandlerOnDispose() -> bool;
            inst fn get_downloadHandler() -> __il::Gc<crate::UnityEngine::Networking::DownloadHandler>;
            inst fn get_downloadedBytes() -> u64;
            static fn get_downloadedBytes_Injected(_unity_self: crate::System::IntPtr) -> u64;
            inst fn get_error() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isDone() -> bool;
            inst fn get_isModifiable() -> bool;
            static fn get_isModifiable_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_method() -> __il::Gc<__il::Il2CppString>;
            inst fn get_responseCode() -> i64;
            static fn get_responseCode_Injected(_unity_self: crate::System::IntPtr) -> i64;
            inst fn get_result() -> crate::UnityEngine::Networking::UnityWebRequest_Result;
            static fn get_result_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Networking::UnityWebRequest_Result;
            inst fn get_uploadHandler() -> __il::Gc<crate::UnityEngine::Networking::UploadHandler>;
            inst fn get_url() -> __il::Gc<__il::Il2CppString>;
            inst fn set_certificateHandler(value: __il::Gc<crate::UnityEngine::Networking::CertificateHandler>);
            inst fn set_disposeCertificateHandlerOnDispose(value: bool);
            inst fn set_disposeDownloadHandlerOnDispose(value: bool);
            inst fn set_disposeUploadHandlerOnDispose(value: bool);
            inst fn set_downloadHandler(value: __il::Gc<crate::UnityEngine::Networking::DownloadHandler>);
            inst fn set_method(value: __il::Gc<__il::Il2CppString>);
            inst fn set_redirectLimit(value: i32);
            inst fn set_timeout(value: i32);
            inst fn set_uploadHandler(value: __il::Gc<crate::UnityEngine::Networking::UploadHandler>);
            inst fn set_uri(value: __il::Gc<crate::System::Uri>);
            inst fn set_url(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Networking+UnityWebRequest+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UnityWebRequest/BindingsMarshaller", feature = "UnityEngine+Networking+UnityWebRequest+BindingsMarshaller")]
    class UnityWebRequest_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(unityWebRequest: __il::Gc<crate::UnityEngine::Networking::UnityWebRequest>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Networking+UnityWebRequest+Result")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UnityWebRequest/Result")]
    enum UnityWebRequest_Result: i32 {
        ConnectionError = 2i32,
        DataProcessingError = 4i32,
        InProgress = 0i32,
        ProtocolError = 3i32,
        Success = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Networking+UnityWebRequest+UnityWebRequestError")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UnityWebRequest/UnityWebRequestError")]
    enum UnityWebRequest_UnityWebRequestError: i32 {
        Aborted = 17i32,
        AccessDenied = 9i32,
        AlreadySent = 35i32,
        CannotConnectToHost = 8i32,
        CannotModifyRequest = 31i32,
        CannotOverrideSystemHeaders = 34i32,
        CannotResolveHost = 7i32,
        CannotResolveProxy = 6i32,
        DataProcessingError = 39i32,
        FailedToReceiveData = 22i32,
        FailedToSendData = 21i32,
        GenericHttpError = 10i32,
        HTTPPostError = 15i32,
        HeaderNameContainsInvalidCharacters = 32i32,
        HeaderValueContainsInvalidCharacters = 33i32,
        InsecureConnectionNotAllowed = 40i32,
        InvalidMethod = 36i32,
        InvalidRedirect = 30i32,
        LoginFailed = 27i32,
        MalformattedUrl = 5i32,
        NoInternetConnection = 38i32,
        NotImplemented = 37i32,
        OK = 0i32,
        OKCached = 1i32,
        OutOfMemory = 13i32,
        ReadError = 12i32,
        ReceivedNoData = 19i32,
        RedirectLimitInvalid = 29i32,
        SDKError = 3i32,
        SSLCACertError = 25i32,
        SSLCannotConnect = 16i32,
        SSLCertificateError = 23i32,
        SSLCipherNotAvailable = 24i32,
        SSLNotSupported = 20i32,
        SSLShutdownFailed = 28i32,
        Timeout = 14i32,
        TooManyRedirects = 18i32,
        Unknown = 2i32,
        UnrecognizedContentEncoding = 26i32,
        UnsupportedProtocol = 4i32,
        WriteError = 11i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Networking+UnityWebRequest+UnityWebRequestMethod")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking", "UnityWebRequest/UnityWebRequestMethod")]
    enum UnityWebRequest_UnityWebRequestMethod: i32 {
        Custom = 4i32,
        Get = 0i32,
        Head = 3i32,
        Post = 1i32,
        Put = 2i32,
    }
}
