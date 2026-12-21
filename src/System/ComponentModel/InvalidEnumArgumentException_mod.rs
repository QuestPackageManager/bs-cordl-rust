use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+InvalidEnumArgumentException")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "InvalidEnumArgumentException", feature = "System+ComponentModel+InvalidEnumArgumentException")]
    class InvalidEnumArgumentException: crate::System::ArgumentException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_i32_Type2(argumentName: __il::Gc<__il::Il2CppString>, invalidValue: i32, enumClass: __il::Gc<crate::System::Type>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_i32_Type2(argumentName: __il::Gc<__il::Il2CppString>, invalidValue: i32, enumClass: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
