use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+ExternalException")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "ExternalException", feature = "System+Runtime+InteropServices+ExternalException")]
    class ExternalException: crate::System::SystemException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_i32_2(message: __il::Gc<__il::Il2CppString>, errorCode: i32);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_i32_2(message: __il::Gc<__il::Il2CppString>, errorCode: i32) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(12) fn get_ErrorCode() -> i32;
        }
    }
}
