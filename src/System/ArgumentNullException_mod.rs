use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ArgumentNullException")]
cordl_type! {
    #[il2cpp("System", "ArgumentNullException", feature = "System+ArgumentNullException")]
    class ArgumentNullException: crate::System::ArgumentException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(paramName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString2(paramName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(paramName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(paramName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
