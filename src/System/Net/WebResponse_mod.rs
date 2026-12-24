use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebResponse")]
cordl_type! {
    #[il2cpp("System.Net", "WebResponse", feature = "System+Net+WebResponse")]
    class WebResponse: crate::System::MarshalByRefObject, contract = WebResponse_Methods {
        implements {
            crate::System::IDisposable,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_IsFromCache: bool,
        }
        methods {
            virtual(9) fn Close();
            inst fn Dispose_0() = "Dispose";
            virtual(10) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(8) fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            virtual(12) fn GetResponseStream() -> __il::Gc<crate::System::IO::Stream>;
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(14) fn get_Headers() -> __il::Gc<crate::System::Net::WebHeaderCollection>;
            virtual(11) fn get_IsFromCache() -> bool;
            virtual(13) fn get_ResponseUri() -> __il::Gc<crate::System::Uri>;
        }
    }
}
