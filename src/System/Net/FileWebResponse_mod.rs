use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FileWebResponse")]
cordl_type! {
    #[il2cpp("System.Net", "FileWebResponse", feature = "System+Net+FileWebResponse")]
    class FileWebResponse: crate::System::Net::WebResponse, fields_at = 0x19 {
        implements {
            crate::System::Net::ICloseEx,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_closed: bool,
            pub m_contentLength: i64,
            pub m_fileAccess: crate::System::IO::FileAccess,
            pub m_headers: __il::Gc<crate::System::Net::WebHeaderCollection>,
            pub m_stream: __il::Gc<crate::System::IO::Stream>,
            pub m_uri: __il::Gc<crate::System::Uri>,
        }
        methods {
            inst fn CheckDisposed();
            virtual(9) fn Close();
            virtual(8) fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            virtual(12) fn GetResponseStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New_FileWebRequest_Uri_FileAccess__cordl_bool0(request: __il::Gc<crate::System::Net::FileWebRequest>, uri: __il::Gc<crate::System::Uri>, access: crate::System::IO::FileAccess, asyncHint: bool);
            ctor fn New_SerializationInfo_StreamingContext1(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Net_ICloseEx_CloseEx(closeState: crate::System::Net::CloseExState) = "System.Net.ICloseEx.CloseEx";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_FileWebRequest_Uri_FileAccess__cordl_bool0(request: __il::Gc<crate::System::Net::FileWebRequest>, uri: __il::Gc<crate::System::Uri>, access: crate::System::IO::FileAccess, asyncHint: bool) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(14) fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            virtual(13) fn get_ResponseUri() -> __il::Gc<crate::System::Uri>;
        }
    }
}
