use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebRequest")]
cordl_type! {
    #[il2cpp("System.Net", "WebRequest", feature = "System+Net+WebRequest")]
    class WebRequest: crate::System::MarshalByRefObject, contract = WebRequest_Methods {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_AuthenticationLevel: crate::System::Net::Security::AuthenticationLevel,
            pub m_ImpersonationLevel: crate::System::Security::Principal::TokenImpersonationLevel,
            pub m_CachePolicy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>,
            pub m_CacheProtocol: __il::Gc<crate::System::Net::Cache::RequestCacheProtocol>,
            pub m_CacheBinding: __il::Gc<crate::System::Net::Cache::RequestCacheBinding>,
        }
        types {
            #[cfg(feature = "System+Net+WebRequest+DesignerWebRequestCreate")]
            pub DesignerWebRequestCreate = crate::System::Net::WebRequest_DesignerWebRequestCreate;
        }
        methods {
            virtual(31) fn Abort();
            virtual(27) fn BeginGetRequestStream(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(25) fn BeginGetResponse(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            static fn Create_Il2CppString1(requestUriString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::WebRequest> = "Create";
            static fn Create_Uri2(requestUri: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Net::WebRequest> = "Create";
            static fn Create_Uri__cordl_bool0(requestUri: __il::Gc<crate::System::Uri>, useUriBase: bool) -> __il::Gc<crate::System::Net::WebRequest> = "Create";
            virtual(28) fn EndGetRequestStream(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::IO::Stream>;
            virtual(26) fn EndGetResponse(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Net::WebResponse>;
            virtual(7) fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            virtual(29) fn GetRequestStreamAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            virtual(24) fn GetResponse() -> __il::Gc<crate::System::Net::WebResponse>;
            virtual(30) fn GetResponseAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::WebResponse>>>;
            inst fn InternalSetCachePolicy(policy: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>);
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            static fn PopulatePrefixList() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn SafeCaptureIdenity() -> __il::Gc<crate::System::Security::Principal::WindowsIdentity>;
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _GetRequestStreamAsync_b__78_0() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>> = "<GetRequestStreamAsync>b__78_0";
            inst fn _GetResponseAsync_b__79_0() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::WebResponse>>> = "<GetResponseAsync>b__79_0";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_CacheProtocol() -> __il::Gc<crate::System::Net::Cache::RequestCacheProtocol>;
            virtual(14) fn get_ContentLength() -> i64;
            virtual(16) fn get_Credentials() -> __il::Gc<crate::System::Net::ICredentials>;
            static fn get_DefaultCachePolicy() -> __il::Gc<crate::System::Net::Cache::RequestCachePolicy>;
            virtual(13) fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            static fn get_InternalDefaultWebProxy() -> __il::Gc<crate::System::Net::IWebProxy>;
            static fn get_InternalSyncObject() -> __il::Gc<__il::Il2CppObject>;
            virtual(9) fn get_Method() -> __il::Gc<__il::Il2CppString>;
            static fn get_PrefixList() -> __il::Gc<crate::System::Collections::ArrayList>;
            virtual(19) fn get_Proxy() -> __il::Gc<crate::System::Net::IWebProxy>;
            virtual(11) fn get_RequestUri() -> __il::Gc<crate::System::Uri>;
            virtual(22) fn get_Timeout() -> i32;
            virtual(18) fn get_UseDefaultCredentials() -> bool;
            virtual(8) fn set_CachePolicy(value: __il::Gc<crate::System::Net::Cache::RequestCachePolicy>);
            inst fn set_CacheProtocol(value: __il::Gc<crate::System::Net::Cache::RequestCacheProtocol>);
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
#[cfg(feature = "cordl_class_System+Net+WebRequest+DesignerWebRequestCreate")]
cordl_type! {
    #[il2cpp("System.Net", "WebRequest/DesignerWebRequestCreate", feature = "System+Net+WebRequest+DesignerWebRequestCreate")]
    class WebRequest_DesignerWebRequestCreate: __il::Il2CppObject {
        implements {
            crate::System::Net::IWebRequestCreate,
        }
        methods {
            inst fn Create(uri: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Net::WebRequest>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
