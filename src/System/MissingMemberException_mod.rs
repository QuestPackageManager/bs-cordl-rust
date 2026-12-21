use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+MissingMemberException")]
cordl_type! {
    #[il2cpp("System", "MissingMemberException", feature = "System+MissingMemberException")]
    class MissingMemberException: crate::System::MemberAccessException {
        fields {
            pub ClassName: __il::Gc<__il::Il2CppString>,
            pub MemberName: __il::Gc<__il::Il2CppString>,
            pub Signature: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            static fn FormatSignature(signature: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
