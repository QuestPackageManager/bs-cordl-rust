use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ObjectHolder")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ObjectHolder", feature = "System+Runtime+Serialization+ObjectHolder")]
    class ObjectHolder: __il::Il2CppObject {
        fields {
            pub m_object: __il::Gc<__il::Il2CppObject>,
            pub m_id: i64,
            pub m_missingElementsRemaining: i32,
            pub m_missingDecendents: i32,
            pub m_serInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
            pub m_surrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>,
            pub m_missingElements: __il::Gc<crate::System::Runtime::Serialization::FixupHolderList>,
            pub m_dependentObjects: __il::Gc<crate::System::Runtime::Serialization::LongList>,
            pub m_next: __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>,
            pub m_flags: i32,
            pub m_markForFixupWhenAvailable: bool,
            pub m_valueFixup: __il::Gc<crate::System::Runtime::Serialization::ValueTypeFixupInfo>,
            pub m_typeLoad: __il::Gc<crate::System::Runtime::Serialization::TypeLoadExceptionHolder>,
            pub m_reachable: bool,
        }
        methods {
            inst fn AddDependency(dependentObject: i64);
            inst fn AddFixup(fixup: __il::Gc<crate::System::Runtime::Serialization::FixupHolder>, manager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>);
            inst fn DecrementFixupsRemaining(manager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>);
            inst fn IncrementDescendentFixups(amount: i32);
            inst fn MarkForCompletionWhenAvailable();
            ctor fn New_Il2CppObject_i64_SerializationInfo_ISerializationSurrogate_i64_FieldInfo_Il2CppArray1(obj: __il::Gc<__il::Il2CppObject>, objID: i64, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, surrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>, idOfContainingObj: i64, field: __il::Gc<crate::System::Reflection::FieldInfo>, arrayIndex: __il::Gc<__il::Il2CppArray<i32>>);
            ctor fn New_Il2CppString_i64_SerializationInfo_ISerializationSurrogate_i64_FieldInfo_Il2CppArray2(obj: __il::Gc<__il::Il2CppString>, objID: i64, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, surrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>, idOfContainingObj: i64, field: __il::Gc<crate::System::Reflection::FieldInfo>, arrayIndex: __il::Gc<__il::Il2CppArray<i32>>);
            ctor fn New_i64_0(objID: i64);
            inst fn RemoveDependency(id: i64);
            inst fn SetFlags();
            inst fn SetObjectValue(obj: __il::Gc<__il::Il2CppObject>, manager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>);
            inst fn UpdateData(obj: __il::Gc<__il::Il2CppObject>, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, surrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>, idOfContainer: i64, field: __il::Gc<crate::System::Reflection::FieldInfo>, arrayIndex: __il::Gc<__il::Il2CppArray<i32>>, manager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>);
            inst fn UpdateDescendentDependencyChain(amount: i32, manager: __il::Gc<crate::System::Runtime::Serialization::ObjectManager>);
            inst fn _ctor_Il2CppObject_i64_SerializationInfo_ISerializationSurrogate_i64_FieldInfo_Il2CppArray1(obj: __il::Gc<__il::Il2CppObject>, objID: i64, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, surrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>, idOfContainingObj: i64, field: __il::Gc<crate::System::Reflection::FieldInfo>, arrayIndex: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
            inst fn _ctor_Il2CppString_i64_SerializationInfo_ISerializationSurrogate_i64_FieldInfo_Il2CppArray2(obj: __il::Gc<__il::Il2CppString>, objID: i64, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, surrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>, idOfContainingObj: i64, field: __il::Gc<crate::System::Reflection::FieldInfo>, arrayIndex: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
            inst fn _ctor_i64_0(objID: i64) = ".ctor";
            inst fn get_CanObjectValueChange() -> bool;
            inst fn get_CanSurrogatedObjectValueChange() -> bool;
            inst fn get_CompletelyFixed() -> bool;
            inst fn get_ContainerID() -> i64;
            inst fn get_DependentObjects() -> __il::Gc<crate::System::Runtime::Serialization::LongList>;
            inst fn get_DirectlyDependentObjects() -> i32;
            inst fn get_HasISerializable() -> bool;
            inst fn get_HasSurrogate() -> bool;
            inst fn get_IsIncompleteObjectReference() -> bool;
            inst fn get_ObjectValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Reachable() -> bool;
            inst fn get_RequiresDelayedFixup() -> bool;
            inst fn get_RequiresSerInfoFixup() -> bool;
            inst fn get_RequiresValueTypeFixup() -> bool;
            inst fn get_SerializationInfo() -> __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>;
            inst fn get_Surrogate() -> __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>;
            inst fn get_TotalDependentObjects() -> i32;
            inst fn get_TypeLoadException() -> __il::Gc<crate::System::Runtime::Serialization::TypeLoadExceptionHolder>;
            inst fn get_TypeLoadExceptionReachable() -> bool;
            inst fn get_ValueFixup() -> __il::Gc<crate::System::Runtime::Serialization::ValueTypeFixupInfo>;
            inst fn get_ValueTypeFixupPerformed() -> bool;
            inst fn set_DependentObjects(value: __il::Gc<crate::System::Runtime::Serialization::LongList>);
            inst fn set_IsIncompleteObjectReference(value: bool);
            inst fn set_Reachable(value: bool);
            inst fn set_RequiresSerInfoFixup(value: bool);
            inst fn set_SerializationInfo(value: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>);
            inst fn set_TypeLoadException(value: __il::Gc<crate::System::Runtime::Serialization::TypeLoadExceptionHolder>);
            inst fn set_ValueTypeFixupPerformed(value: bool);
        }
    }
}
