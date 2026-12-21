use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+SocketException")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "SocketException", feature = "System+Net+Sockets+SocketException")]
    class SocketException: crate::System::ComponentModel::Win32Exception {
        fields {
            pub m_EndPoint: __il::Gc<crate::System::Net::EndPoint>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext4(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_SocketError3(socketError: crate::System::Net::Sockets::SocketError);
            ctor fn New_i32_2(errorCode: i32);
            ctor fn New_i32_Il2CppString1(error: i32, message: __il::Gc<__il::Il2CppString>);
            static fn WSAGetLastError_icall() -> i32;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext4(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_SocketError3(socketError: crate::System::Net::Sockets::SocketError) = ".ctor";
            inst fn _ctor_i32_2(errorCode: i32) = ".ctor";
            inst fn _ctor_i32_Il2CppString1(error: i32, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(12) fn get_ErrorCode() -> i32;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SocketErrorCode() -> crate::System::Net::Sockets::SocketError;
        }
    }
}
