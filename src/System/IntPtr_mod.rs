use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IntPtr")]
cordl_type! {
    #[il2cpp("System", "IntPtr", feature = "System+IntPtr")]
    struct IntPtr {
        implements {
            crate::System::IEquatable_1<crate::System::IntPtr>,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn Add(pointer: crate::System::IntPtr, offset: i32) -> crate::System::IntPtr;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsNull() -> bool;
            inst fn System_IEquatable_System_IntPtr__Equals(other: crate::System::IntPtr) -> bool = "System.IEquatable<System.IntPtr>.Equals";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn ToInt32() -> i32;
            inst fn ToInt64() -> i64;
            inst fn ToPointer() -> __il::Gc<__il::Il2CppObject>;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString1(format: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_0(value: i32) = ".ctor";
            inst fn _ctor_i64_1(value: i64) = ".ctor";
            static fn get_Size() -> i32;
            static fn op_Addition(pointer: crate::System::IntPtr, offset: i32) -> crate::System::IntPtr;
            static fn op_Equality(value1: crate::System::IntPtr, value2: crate::System::IntPtr) -> bool;
            static fn op_Explicit_Il2CppObject2(value: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr = "op_Explicit";
            static fn op_Explicit_IntPtr3(value: crate::System::IntPtr) -> i32 = "op_Explicit";
            static fn op_Explicit_IntPtr4(value: crate::System::IntPtr) -> i64 = "op_Explicit";
            static fn op_Explicit_IntPtr5(value: crate::System::IntPtr) -> __il::Gc<__il::Il2CppObject> = "op_Explicit";
            static fn op_Explicit_i32_0(value: i32) -> crate::System::IntPtr = "op_Explicit";
            static fn op_Explicit_i64_1(value: i64) -> crate::System::IntPtr = "op_Explicit";
            static fn op_Inequality(value1: crate::System::IntPtr, value2: crate::System::IntPtr) -> bool;
            static fn op_Subtraction(pointer: crate::System::IntPtr, offset: i32) -> crate::System::IntPtr;
        }
    }
}
