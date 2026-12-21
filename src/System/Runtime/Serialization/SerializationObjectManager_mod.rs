use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SerializationObjectManager")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SerializationObjectManager", feature = "System+Runtime+Serialization+SerializationObjectManager")]
    class SerializationObjectManager: __il::Il2CppObject {
        fields {
            pub _objectSeenTable: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppObject>>>,
            pub _context: crate::System::Runtime::Serialization::StreamingContext,
            pub _onSerializedHandler: __il::Gc<crate::System::Runtime::Serialization::SerializationEventHandler>,
        }
        methods {
            inst fn AddOnSerialized(obj: __il::Gc<__il::Il2CppObject>);
            ctor fn New(context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn RaiseOnSerializedEvent();
            inst fn RegisterObject(obj: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
