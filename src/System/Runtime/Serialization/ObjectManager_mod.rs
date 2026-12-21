use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ObjectManager")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ObjectManager", feature = "System+Runtime+Serialization+ObjectManager")]
    class ObjectManager: __il::Il2CppObject {
        fields {
            pub m_onDeserializationHandler: __il::Gc<crate::System::Runtime::Serialization::DeserializationEventHandler>,
            pub m_onDeserializedHandler: __il::Gc<crate::System::Runtime::Serialization::SerializationEventHandler>,
            pub m_objects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Serialization::ObjectHolder>>>,
            pub m_topObject: __il::Gc<__il::Il2CppObject>,
            pub m_specialFixupObjects: __il::Gc<crate::System::Runtime::Serialization::ObjectHolderList>,
            pub m_fixupCount: i64,
            pub m_selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>,
            pub m_context: crate::System::Runtime::Serialization::StreamingContext,
        }
        methods {
            inst fn AddObjectHolder(holder: __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>);
            virtual(10) fn AddOnDeserialization(handler: __il::Gc<crate::System::Runtime::Serialization::DeserializationEventHandler>);
            virtual(11) fn AddOnDeserialized(obj: __il::Gc<__il::Il2CppObject>);
            inst fn CanCallGetType(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CompleteISerializableObject(obj: __il::Gc<__il::Il2CppObject>, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn CompleteObject(holder: __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>, bObjectFullyComplete: bool);
            virtual(5) fn DoFixups();
            inst fn DoNewlyRegisteredObjectFixups(holder: __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>);
            inst fn DoValueTypeFixup(memberToFix: __il::Gc<crate::System::Reflection::FieldInfo>, holder: __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>, value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn FindObjectHolder(objectID: i64) -> __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>;
            inst fn FindOrCreateObjectHolder(objectID: i64) -> __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>;
            inst fn FixupSpecialObject(holder: __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>);
            inst fn GetCompletionInfo(fixup: __il::Gc<crate::System::Runtime::Serialization::FixupHolder>, holder: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::ObjectHolder>>, member: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, bThrowIfMissing: bool) -> bool;
            static fn GetConstructor(t: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<crate::System::Reflection::RuntimeConstructorInfo>;
            virtual(4) fn GetObject(objectID: i64) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, checkSecurity: bool, isCrossAppDomain: bool);
            virtual(9) fn RaiseDeserializationEvent();
            virtual(12) fn RaiseOnDeserializedEvent(obj: __il::Gc<__il::Il2CppObject>);
            inst fn RaiseOnDeserializingEvent(obj: __il::Gc<__il::Il2CppObject>);
            virtual(8) fn RecordArrayElementFixup(arrayToBeFixed: i64, indices: __il::Gc<__il::Il2CppArray<i32>>, objectRequired: i64);
            virtual(7) fn RecordDelayedFixup(objectToBeFixed: i64, memberName: __il::Gc<__il::Il2CppString>, objectRequired: i64);
            virtual(6) fn RecordFixup(objectToBeFixed: i64, member: __il::Gc<crate::System::Reflection::MemberInfo>, objectRequired: i64);
            inst fn RegisterFixup(fixup: __il::Gc<crate::System::Runtime::Serialization::FixupHolder>, objectToBeFixed: i64, objectRequired: i64);
            inst fn RegisterObject(obj: __il::Gc<__il::Il2CppObject>, objectID: i64, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, idOfContainingObj: i64, member: __il::Gc<crate::System::Reflection::MemberInfo>, arrayIndex: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn RegisterString(obj: __il::Gc<__il::Il2CppString>, objectID: i64, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, idOfContainingObj: i64, member: __il::Gc<crate::System::Reflection::MemberInfo>);
            inst fn ResolveObjectReference(holder: __il::Gc<crate::System::Runtime::Serialization::ObjectHolder>) -> bool;
            inst fn _ctor(selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>, context: crate::System::Runtime::Serialization::StreamingContext, checkSecurity: bool, isCrossAppDomain: bool) = ".ctor";
            inst fn get_SpecialFixupObjects() -> __il::Gc<crate::System::Runtime::Serialization::ObjectHolderList>;
            inst fn get_TopObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_TopObject(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
