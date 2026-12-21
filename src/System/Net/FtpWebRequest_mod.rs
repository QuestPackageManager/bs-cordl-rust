use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FtpWebRequest")]
cordl_type! {
    #[il2cpp("System.Net", "FtpWebRequest", feature = "System+Net+FtpWebRequest")]
    class FtpWebRequest: crate::System::Net::WebRequest {
        fields {
            pub _syncObject: __il::Gc<__il::Il2CppObject>,
            pub _authInfo: __il::Gc<crate::System::Net::ICredentials>,
            pub _uri: __il::Gc<crate::System::Uri>,
            pub _methodInfo: __il::Gc<crate::System::Net::FtpMethodInfo>,
            pub _renameTo: __il::Gc<__il::Il2CppString>,
            pub _getRequestStreamStarted: bool,
            pub _getResponseStarted: bool,
            pub _startTime: crate::System::DateTime,
            pub _timeout: i32,
            pub _remainingTimeout: i32,
            pub _contentLength: i64,
            pub _contentOffset: i64,
            pub _clientCertificates: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>,
            pub _passive: bool,
            pub _binary: bool,
            pub _connectionGroupName: __il::Gc<__il::Il2CppString>,
            pub _async: bool,
            pub _aborted: bool,
            pub _timedOut: bool,
            pub _exception: __il::Gc<crate::System::Exception>,
            pub _timerQueue: __il::Gc<crate::System::Net::TimerThread_Queue>,
            pub _timerCallback: __il::Gc<crate::System::Net::TimerThread_Callback>,
            pub _enableSsl: bool,
            pub _connection: __il::Gc<crate::System::Net::FtpControlStream>,
            pub _stream: __il::Gc<crate::System::IO::Stream>,
            pub _requestStage: crate::System::Net::FtpWebRequest_RequestStage,
            pub _onceFailed: bool,
            pub _ftpRequestHeaders: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub _ftpWebResponse: __il::Gc<crate::System::Net::FtpWebResponse>,
            pub _readWriteTimeout: i32,
            pub _writeAsyncResult: __il::Gc<crate::System::Net::ContextAwareResult>,
            pub _readAsyncResult: __il::Gc<crate::System::Net::LazyAsyncResult>,
            pub _requestCompleteAsyncResult: __il::Gc<crate::System::Net::LazyAsyncResult>,
        }
        types {
            #[cfg(feature = "System+Net+FtpWebRequest+RequestStage")]
            pub RequestStage = crate::System::Net::FtpWebRequest_RequestStage;
        }
        methods {
            virtual(31) fn Abort();
            inst fn AsyncRequestCallback(obj: __il::Gc<__il::Il2CppObject>);
            inst fn AttemptedRecovery(e: __il::Gc<crate::System::Exception>) -> bool;
            virtual(27) fn BeginGetRequestStream(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(25) fn BeginGetResponse(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn CheckError();
            inst fn CreateConnection() -> __il::Gc<crate::System::Net::FtpControlStream>;
            inst fn CreateConnectionAsync();
            inst fn DataStreamClosed(closeState: crate::System::Net::CloseExState);
            virtual(28) fn EndGetRequestStream(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::IO::Stream>;
            virtual(26) fn EndGetResponse(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Net::WebResponse>;
            inst fn EnsureFtpWebResponse(exception: __il::Gc<crate::System::Exception>);
            inst fn FinishRequestStage(stage: crate::System::Net::FtpWebRequest_RequestStage) -> crate::System::Net::FtpWebRequest_RequestStage;
            virtual(24) fn GetResponse() -> __il::Gc<crate::System::Net::WebResponse>;
            ctor fn New(uri: __il::Gc<crate::System::Uri>);
            inst fn RequestCallback(obj: __il::Gc<__il::Il2CppObject>);
            inst fn SetException(exception: __il::Gc<crate::System::Exception>);
            inst fn SubmitRequest(isAsync: bool);
            inst fn SyncRequestCallback(obj: __il::Gc<__il::Il2CppObject>);
            inst fn TimedSubmitRequestHelper(isAsync: bool) -> __il::Gc<crate::System::IO::Stream>;
            inst fn TimerCallback(timer: __il::Gc<crate::System::Net::TimerThread_Timer>, timeNoticed: i32, context: __il::Gc<__il::Il2CppObject>);
            inst fn TranslateConnectException(e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception>;
            inst fn _ctor(uri: __il::Gc<crate::System::Uri>) = ".ctor";
            inst fn get_Aborted() -> bool;
            inst fn get_ClientCertificates() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>;
            virtual(14) fn get_ContentLength() -> i64;
            inst fn get_ContentOffset() -> i64;
            virtual(16) fn get_Credentials() -> __il::Gc<crate::System::Net::ICredentials>;
            inst fn get_EnableSsl() -> bool;
            virtual(13) fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            inst fn get_InUse() -> bool;
            virtual(9) fn get_Method() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MethodInfo() -> __il::Gc<crate::System::Net::FtpMethodInfo>;
            virtual(19) fn get_Proxy() -> __il::Gc<crate::System::Net::IWebProxy>;
            inst fn get_ReadWriteTimeout() -> i32;
            inst fn get_RemainingTimeout() -> i32;
            inst fn get_RenameTo() -> __il::Gc<__il::Il2CppString>;
            virtual(11) fn get_RequestUri() -> __il::Gc<crate::System::Uri>;
            virtual(22) fn get_Timeout() -> i32;
            inst fn get_TimerQueue() -> __il::Gc<crate::System::Net::TimerThread_Queue>;
            inst fn get_UseBinary() -> bool;
            virtual(18) fn get_UseDefaultCredentials() -> bool;
            inst fn get_UsePassive() -> bool;
            virtual(8) fn set_CachePolicy(value: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>);
            virtual(12) fn set_ConnectionGroupName(value: __il::Gc<__il::Il2CppString>);
            virtual(15) fn set_ContentLength(value: i64);
            virtual(17) fn set_Credentials(value: __il::Gc<crate::System::Net::ICredentials>);
            virtual(10) fn set_Method(value: __il::Gc<__il::Il2CppString>);
            virtual(21) fn set_PreAuthenticate(value: bool);
            virtual(20) fn set_Proxy(value: __il::Gc<crate::System::Net::IWebProxy>);
            virtual(23) fn set_Timeout(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+FtpWebRequest+RequestStage")]
cordl_type! {
    #[il2cpp("System.Net", "FtpWebRequest/RequestStage")]
    enum FtpWebRequest_RequestStage: i32 {
        CheckForError = 0i32,
        ReadReady = 3i32,
        ReleaseConnection = 4i32,
        RequestStarted = 1i32,
        WriteReady = 2i32,
    }
}
