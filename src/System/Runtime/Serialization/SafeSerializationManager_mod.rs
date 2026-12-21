use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SafeSerializationManager")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SafeSerializationManager", feature = "System+Runtime+Serialization+SafeSerializationManager")]
    class SafeSerializationManager: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IObjectReference,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_serializedStates: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppObject>>>,
            pub m_savedSerializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
            pub m_realObject: __il::Gc<__il::Il2CppObject>,
            pub m_realType: __il::Gc<crate::System::RuntimeType>,
            pub SerializeObjectState: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::System::Runtime::Serialization::SafeSerializationEventArgs>>>,
        }
        methods {
            inst fn CompleteDeserialization(deserializedObject: __il::Gc<__il::Il2CppObject>);
            inst fn CompleteSerialization(serializedObject: __il::Gc<__il::Il2CppObject>, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnDeserialized(context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_IObjectReference_GetRealObject(context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject> = "System.Runtime.Serialization.IObjectReference.GetRealObject";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_IsActive() -> bool;
        }
    }
}
