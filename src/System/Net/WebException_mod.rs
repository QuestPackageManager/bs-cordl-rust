use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebException")]
cordl_type! {
    #[il2cpp("System.Net", "WebException", feature = "System+Net+WebException")]
    class WebException: crate::System::InvalidOperationException, fields_at = 0x8c {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_Status: crate::System::Net::WebExceptionStatus,
            pub m_Response: __il::Gc<crate::System::Net::WebResponse>,
            pub m_InternalStatus: crate::System::Net::WebExceptionInternalStatus,
        }
        methods {
            virtual(10) fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Exception_WebExceptionStatus_WebResponse5(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, status: crate::System::Net::WebExceptionStatus, response: __il::Gc<crate::System::Net::WebResponse>);
            ctor fn New_Il2CppString_Exception_WebExceptionStatus_WebResponse_WebExceptionInternalStatus7(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, status: crate::System::Net::WebExceptionStatus, response: __il::Gc<crate::System::Net::WebResponse>, internalStatus: crate::System::Net::WebExceptionInternalStatus);
            ctor fn New_Il2CppString_Il2CppString_Exception_WebExceptionStatus_WebResponse6(message: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, status: crate::System::Net::WebExceptionStatus, response: __il::Gc<crate::System::Net::WebResponse>);
            ctor fn New_Il2CppString_Il2CppString_Exception_WebExceptionStatus_WebResponse_WebExceptionInternalStatus8(message: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, status: crate::System::Net::WebExceptionStatus, response: __il::Gc<crate::System::Net::WebResponse>, internalStatus: crate::System::Net::WebExceptionInternalStatus);
            ctor fn New_Il2CppString_WebExceptionStatus3(message: __il::Gc<__il::Il2CppString>, status: crate::System::Net::WebExceptionStatus);
            ctor fn New_Il2CppString_WebExceptionStatus_WebExceptionInternalStatus_Exception4(message: __il::Gc<__il::Il2CppString>, status: crate::System::Net::WebExceptionStatus, internalStatus: crate::System::Net::WebExceptionInternalStatus, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext9(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception_WebExceptionStatus_WebResponse5(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, status: crate::System::Net::WebExceptionStatus, response: __il::Gc<crate::System::Net::WebResponse>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception_WebExceptionStatus_WebResponse_WebExceptionInternalStatus7(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, status: crate::System::Net::WebExceptionStatus, response: __il::Gc<crate::System::Net::WebResponse>, internalStatus: crate::System::Net::WebExceptionInternalStatus) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Exception_WebExceptionStatus_WebResponse6(message: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, status: crate::System::Net::WebExceptionStatus, response: __il::Gc<crate::System::Net::WebResponse>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Exception_WebExceptionStatus_WebResponse_WebExceptionInternalStatus8(message: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, status: crate::System::Net::WebExceptionStatus, response: __il::Gc<crate::System::Net::WebResponse>, internalStatus: crate::System::Net::WebExceptionInternalStatus) = ".ctor";
            inst fn _ctor_Il2CppString_WebExceptionStatus3(message: __il::Gc<__il::Il2CppString>, status: crate::System::Net::WebExceptionStatus) = ".ctor";
            inst fn _ctor_Il2CppString_WebExceptionStatus_WebExceptionInternalStatus_Exception4(message: __il::Gc<__il::Il2CppString>, status: crate::System::Net::WebExceptionStatus, internalStatus: crate::System::Net::WebExceptionInternalStatus, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext9(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Response() -> __il::Gc<crate::System::Net::WebResponse>;
            inst fn get_Status() -> crate::System::Net::WebExceptionStatus;
        }
    }
}
