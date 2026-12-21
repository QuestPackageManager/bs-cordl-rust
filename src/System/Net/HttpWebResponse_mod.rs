use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpWebResponse")]
cordl_type! {
    #[il2cpp("System.Net", "HttpWebResponse", feature = "System+Net+HttpWebResponse")]
    class HttpWebResponse: crate::System::Net::WebResponse {
        implements {
            crate::System::IDisposable,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub uri: __il::Gc<crate::System::Uri>,
            pub webHeaders: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub cookieCollection: __il::Gc<crate::System::Net::CookieCollection>,
            pub method: __il::Gc<__il::Il2CppString>,
            pub version: __il::Gc<crate::System::Version>,
            pub statusCode: crate::System::Net::HttpStatusCode,
            pub statusDescription: __il::Gc<__il::Il2CppString>,
            pub contentLength: i64,
            pub contentType: __il::Gc<__il::Il2CppString>,
            pub cookie_container: __il::Gc<crate::System::Net::CookieContainer>,
            pub disposed: bool,
            pub stream: __il::Gc<crate::System::IO::Stream>,
        }
        methods {
            inst fn CheckDisposed();
            virtual(9) fn Close();
            virtual(10) fn Dispose(disposing: bool);
            inst fn FillCookies();
            virtual(8) fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            virtual(12) fn GetResponseStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext3(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Uri_Il2CppString_HttpStatusCode_WebHeaderCollection1(uri: __il::Gc<crate::System::Uri>, method: __il::Gc<__il::Il2CppString>, status: crate::System::Net::HttpStatusCode, headers: __il::Gc<crate::System::Net::WebHeaderCollection>);
            ctor fn New_Uri_Il2CppString_WebResponseStream_CookieContainer2(uri: __il::Gc<crate::System::Uri>, method: __il::Gc<__il::Il2CppString>, stream: __il::Gc<crate::System::Net::WebResponseStream>, container: __il::Gc<crate::System::Net::CookieContainer>);
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_Uri_Il2CppString_HttpStatusCode_WebHeaderCollection1(uri: __il::Gc<crate::System::Uri>, method: __il::Gc<__il::Il2CppString>, status: crate::System::Net::HttpStatusCode, headers: __il::Gc<crate::System::Net::WebHeaderCollection>) = ".ctor";
            inst fn _ctor_Uri_Il2CppString_WebResponseStream_CookieContainer2(uri: __il::Gc<crate::System::Uri>, method: __il::Gc<__il::Il2CppString>, stream: __il::Gc<crate::System::Net::WebResponseStream>, container: __il::Gc<crate::System::Net::CookieContainer>) = ".ctor";
            virtual(14) fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            virtual(13) fn get_ResponseUri() -> __il::Gc<crate::System::Uri>;
            virtual(15) fn get_StatusCode() -> crate::System::Net::HttpStatusCode;
            virtual(16) fn get_StatusDescription() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
