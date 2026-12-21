use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+RuntimeMethodHandle")]
cordl_type! {
    #[il2cpp("System", "RuntimeMethodHandle", feature = "System+RuntimeMethodHandle")]
    struct RuntimeMethodHandle {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub value: crate::System::IntPtr,
        }
        methods {
            static fn ConstructInstantiation(method: __il::Gc<crate::System::Reflection::RuntimeMethodInfo>, format: crate::System::TypeNameFormatFlags) -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn IsNullHandle() -> bool;
            inst fn _ctor_IntPtr0(v: crate::System::IntPtr) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Value() -> crate::System::IntPtr;
        }
    }
}
