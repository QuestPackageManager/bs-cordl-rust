use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+IOException")]
cordl_type! {
    #[il2cpp("System.IO", "IOException", feature = "System+IO+IOException")]
    class IOException: crate::System::SystemException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_i32_2(message: __il::Gc<__il::Il2CppString>, hresult: i32);
            ctor fn New_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_i32_2(message: __il::Gc<__il::Il2CppString>, hresult: i32) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
