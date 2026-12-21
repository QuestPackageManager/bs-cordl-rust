use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FileWebRequest")]
cordl_type! {
    #[il2cpp("System.Net", "FileWebRequest", feature = "System+Net+FileWebRequest")]
    class FileWebRequest: crate::System::Net::WebRequest {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_connectionGroupName: __il::Gc<__il::Il2CppString>,
            pub m_contentLength: i64,
            pub m_credentials: __il::Gc<crate::System::Net::ICredentials>,
            pub m_fileAccess: crate::System::IO::FileAccess,
            pub m_headers: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub m_method: __il::Gc<__il::Il2CppString>,
            pub m_preauthenticate: bool,
            pub m_proxy: __il::Gc<crate::System::Net::IWebProxy>,
            pub m_readerEvent: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub m_readPending: bool,
            pub m_response: __il::Gc<crate::System::Net::WebResponse>,
            pub m_stream: __il::Gc<crate::System::IO::Stream>,
            pub m_syncHint: bool,
            pub m_timeout: i32,
            pub m_uri: __il::Gc<crate::System::Uri>,
            pub m_writePending: bool,
            pub m_writing: bool,
            pub m_WriteAResult: __il::Gc<crate::System::Net::LazyAsyncResult>,
            pub m_ReadAResult: __il::Gc<crate::System::Net::LazyAsyncResult>,
            pub m_Aborted: i32,
        }
        methods {
            virtual(31) fn Abort();
            virtual(27) fn BeginGetRequestStream(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(25) fn BeginGetResponse(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn CanGetRequestStream() -> bool;
            virtual(28) fn EndGetRequestStream(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::IO::Stream>;
            virtual(26) fn EndGetResponse(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Net::WebResponse>;
            virtual(7) fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            static fn GetRequestStreamCallback(state: __il::Gc<__il::Il2CppObject>);
            virtual(24) fn GetResponse() -> __il::Gc<crate::System::Net::WebResponse>;
            static fn GetResponseCallback(state: __il::Gc<__il::Il2CppObject>);
            ctor fn New_SerializationInfo_StreamingContext1(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Uri0(uri: __il::Gc<crate::System::Uri>);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn UnblockReader();
            inst fn _ctor_SerializationInfo_StreamingContext1(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_Uri0(uri: __il::Gc<crate::System::Uri>) = ".ctor";
            inst fn get_Aborted() -> bool;
            virtual(14) fn get_ContentLength() -> i64;
            virtual(16) fn get_Credentials() -> __il::Gc<crate::System::Net::ICredentials>;
            virtual(13) fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            virtual(9) fn get_Method() -> __il::Gc<__il::Il2CppString>;
            virtual(19) fn get_Proxy() -> __il::Gc<crate::System::Net::IWebProxy>;
            virtual(11) fn get_RequestUri() -> __il::Gc<crate::System::Uri>;
            virtual(22) fn get_Timeout() -> i32;
            virtual(18) fn get_UseDefaultCredentials() -> bool;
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
