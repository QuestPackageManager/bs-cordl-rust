use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HttpListenerException")]
cordl_type! {
    #[il2cpp("System.Net", "HttpListenerException", feature = "System+Net+HttpListenerException")]
    class HttpListenerException: crate::System::ComponentModel::Win32Exception {
        methods {
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext2(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_i32_Il2CppString1(errorCode: i32, message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_Il2CppString1(errorCode: i32, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(12) fn get_ErrorCode() -> i32;
        }
    }
}
