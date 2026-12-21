use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+RuntimeFieldHandle")]
cordl_type! {
    #[il2cpp("System", "RuntimeFieldHandle", feature = "System+RuntimeFieldHandle")]
    struct RuntimeFieldHandle {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub value: crate::System::IntPtr,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            static fn SetValue(field: __il::Gc<crate::System::Reflection::RuntimeFieldInfo>, obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, fieldType: __il::Gc<crate::System::RuntimeType>, fieldAttr: crate::System::Reflection::FieldAttributes, declaringType: __il::Gc<crate::System::RuntimeType>, domainInitialized: __il::ByRefMut<bool>);
            static fn SetValueDirect(field: __il::Gc<crate::System::Reflection::RuntimeFieldInfo>, fieldType: __il::Gc<crate::System::RuntimeType>, pTypedRef: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>, contextType: __il::Gc<crate::System::RuntimeType>);
            static fn SetValueInternal(fi: __il::Gc<crate::System::Reflection::FieldInfo>, obj: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_IntPtr0(v: crate::System::IntPtr) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Value() -> crate::System::IntPtr;
        }
    }
}
