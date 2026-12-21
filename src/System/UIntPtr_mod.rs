use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UIntPtr")]
cordl_type! {
    #[il2cpp("System", "UIntPtr", feature = "System+UIntPtr")]
    struct UIntPtr {
        implements {
            crate::System::IEquatable_1<crate::System::UIntPtr>,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _pointer: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn System_IEquatable_System_UIntPtr__Equals(other: crate::System::UIntPtr) -> bool = "System.IEquatable<System.UIntPtr>.Equals";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn ToPointer() -> __il::Gc<__il::Il2CppObject>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_u32_1(value: u32) = ".ctor";
            inst fn _ctor_u64_0(value: u64) = ".ctor";
            static fn get_Size() -> i32;
            static fn op_Equality(value1: crate::System::UIntPtr, value2: crate::System::UIntPtr) -> bool;
            static fn op_Explicit_UIntPtr0(value: crate::System::UIntPtr) -> u64 = "op_Explicit";
            static fn op_Explicit_UIntPtr1(value: crate::System::UIntPtr) -> u32 = "op_Explicit";
            static fn op_Explicit_UIntPtr3(value: crate::System::UIntPtr) -> __il::Gc<__il::Il2CppObject> = "op_Explicit";
            static fn op_Explicit_u32_4(value: u32) -> crate::System::UIntPtr = "op_Explicit";
            static fn op_Explicit_u64_2(value: u64) -> crate::System::UIntPtr = "op_Explicit";
            static fn op_Inequality(value1: crate::System::UIntPtr, value2: crate::System::UIntPtr) -> bool;
        }
    }
}
