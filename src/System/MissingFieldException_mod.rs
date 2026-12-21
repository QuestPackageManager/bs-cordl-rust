use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+MissingFieldException")]
cordl_type! {
    #[il2cpp("System", "MissingFieldException", feature = "System+MissingFieldException")]
    class MissingFieldException: crate::System::MissingMemberException {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString2(className: __il::Gc<__il::Il2CppString>, fieldName: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(className: __il::Gc<__il::Il2CppString>, fieldName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
