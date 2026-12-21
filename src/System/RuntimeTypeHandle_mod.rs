use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+RuntimeTypeHandle")]
cordl_type! {
    #[il2cpp("System", "RuntimeTypeHandle", feature = "System+RuntimeTypeHandle")]
    struct RuntimeTypeHandle {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub value: crate::System::IntPtr,
        }
        methods {
            static fn CanCastTo(_cordl_type: __il::Gc<crate::System::RuntimeType>, target: __il::Gc<crate::System::RuntimeType>) -> bool;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RuntimeTypeHandle1(handle: crate::System::RuntimeTypeHandle) -> bool = "Equals";
            static fn GetArrayRank(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> i32;
            static fn GetAssembly(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<crate::System::Reflection::RuntimeAssembly>;
            static fn GetAttributes(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> crate::System::Reflection::TypeAttributes;
            static fn GetBaseType(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<crate::System::RuntimeType>;
            static fn GetCorElementType(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> crate::System::Reflection::CorElementType;
            static fn GetElementType(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<crate::System::RuntimeType>;
            static fn GetGenericParameterInfo(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> crate::System::IntPtr;
            static fn GetGenericTypeDefinition(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<crate::System::Type>;
            static fn GetGenericTypeDefinition_impl(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<crate::System::Type>;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetMetadataToken(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> i32;
            static fn GetModule(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<crate::System::Reflection::RuntimeModule>;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            static fn GetToken(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> i32;
            static fn GetTypeByName(typeName: __il::Gc<__il::Il2CppString>, throwOnError: bool, ignoreCase: bool, reflectionOnly: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>, loadTypeFromPartialName: bool) -> __il::Gc<crate::System::RuntimeType>;
            static fn HasElementType(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn HasInstantiation(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn HasReferences(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsArray(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsByRef(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsComObject_RuntimeType0(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool = "IsComObject";
            static fn IsComObject__cordl_bool1(_cordl_type: __il::Gc<crate::System::RuntimeType>, isGenericCOM: bool) -> bool = "IsComObject";
            static fn IsContextful(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsEquivalentTo(rtType1: __il::Gc<crate::System::RuntimeType>, rtType2: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsGenericTypeDefinition(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsGenericVariable(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsInstanceOfType(_cordl_type: __il::Gc<crate::System::RuntimeType>, o: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn IsInterface(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsPointer(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsPrimitive(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsSubclassOf(childType: __il::Gc<crate::System::RuntimeType>, baseType: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn IsSzArray(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            inst fn _ctor_IntPtr0(val: crate::System::IntPtr) = ".ctor";
            inst fn _ctor_RuntimeType1(_cordl_type: __il::Gc<crate::System::RuntimeType>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Value() -> crate::System::IntPtr;
            static fn internal_from_name(name: __il::Gc<__il::Il2CppString>, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>, callerAssembly: __il::Gc<crate::System::Reflection::Assembly>, throwOnError: bool, ignoreCase: bool, reflectionOnly: bool) -> __il::Gc<crate::System::RuntimeType>;
            static fn is_subclass_of(childType: crate::System::IntPtr, baseType: crate::System::IntPtr) -> bool;
            static fn type_is_assignable_from(a: __il::Gc<crate::System::Type>, b: __il::Gc<crate::System::Type>) -> bool;
        }
    }
}
