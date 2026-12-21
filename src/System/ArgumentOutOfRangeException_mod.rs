use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ArgumentOutOfRangeException")]
cordl_type! {
    #[il2cpp("System", "ArgumentOutOfRangeException", feature = "System+ArgumentOutOfRangeException")]
    class ArgumentOutOfRangeException: crate::System::ArgumentException {
        fields {
            pub _actualValue: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString1(paramName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppObject_Il2CppString3(paramName: __il::Gc<__il::Il2CppString>, actualValue: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString2(paramName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(paramName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppObject_Il2CppString3(paramName: __il::Gc<__il::Il2CppString>, actualValue: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(paramName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
