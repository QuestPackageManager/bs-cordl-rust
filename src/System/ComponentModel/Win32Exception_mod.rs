use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Win32Exception")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "Win32Exception", feature = "System+ComponentModel+Win32Exception")]
    class Win32Exception: crate::System::Runtime::InteropServices::ExternalException, fields_at = 0x8c {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub nativeErrorCode: i32,
        }
        methods {
            static fn GetErrorMessage(error: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_i32_1(error: i32);
            ctor fn New_i32_Il2CppString2(error: i32, message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_1(error: i32) = ".ctor";
            inst fn _ctor_i32_Il2CppString2(error: i32, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_NativeErrorCode() -> i32;
        }
    }
}
