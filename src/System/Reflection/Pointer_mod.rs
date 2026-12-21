use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+Pointer")]
cordl_type! {
    #[il2cpp("System.Reflection", "Pointer", feature = "System+Reflection+Pointer")]
    class Pointer: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _ptr: __il::Gc<__il::Il2CppObject>,
            pub _ptrType: __il::Gc<crate::System::Type>,
        }
        methods {
            static fn Box(ptr: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(ptr: __il::Gc<__il::Il2CppObject>, ptrType: __il::Gc<crate::System::Type>);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            static fn Unbox(ptr: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor(ptr: __il::Gc<__il::Il2CppObject>, ptrType: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
