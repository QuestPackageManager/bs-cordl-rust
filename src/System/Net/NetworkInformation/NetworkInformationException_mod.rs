use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+NetworkInformationException")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "NetworkInformationException", feature = "System+Net+NetworkInformation+NetworkInformationException")]
    class NetworkInformationException: crate::System::ComponentModel::Win32Exception {
        methods {
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(12) fn get_ErrorCode() -> i32;
        }
    }
}
