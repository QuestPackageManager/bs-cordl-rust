use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+FormatterServices")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "FormatterServices", feature = "System+Runtime+Serialization+FormatterServices")]
    class FormatterServices: __il::Il2CppObject {
        methods {
            static fn CheckSerializable(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> bool;
            static fn GetClrAssemblyName(_cordl_type: __il::Gc<crate::System::Type>, hasTypeForwardedFrom: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppString>;
            static fn GetClrTypeFullName(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetClrTypeFullNameForArray(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetClrTypeFullNameForNonArrayTypes(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString>;
            static fn GetEnableUnsafeTypeForwarders() -> bool;
            static fn GetObjectData(obj: __il::Gc<__il::Il2CppObject>, members: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MemberInfo>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            static fn GetParentTypes(parentType: __il::Gc<crate::System::RuntimeType>, parentTypes: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::System::RuntimeType>>>>, parentTypeCount: __il::ByRefMut<i32>) -> bool;
            static fn GetSerializableMembers_RuntimeType0(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MemberInfo>>> = "GetSerializableMembers";
            static fn GetSerializableMembers_Type_StreamingContext1(_cordl_type: __il::Gc<crate::System::Type>, context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MemberInfo>>> = "GetSerializableMembers";
            static fn GetTypeFromAssembly(assem: __il::Gc<crate::System::Reflection::Assembly>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            static fn GetUninitializedObject(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn InternalGetSerializableMembers(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MemberInfo>>>;
            static fn LoadAssemblyFromString(assemblyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::Assembly>;
            static fn LoadAssemblyFromStringNoThrow(assemblyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::Assembly>;
            static fn PopulateObjectMembers(obj: __il::Gc<__il::Il2CppObject>, members: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MemberInfo>>>, data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn SerializationSetValue(fi: __il::Gc<crate::System::Reflection::MemberInfo>, target: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            static fn UnsafeTypeForwardersIsEnabled() -> bool;
            static fn nativeGetUninitializedObject(_cordl_type: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
