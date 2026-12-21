use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SerializationEventsCache")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SerializationEventsCache", feature = "System+Runtime+Serialization+SerializationEventsCache")]
    class SerializationEventsCache: __il::Il2CppObject {
        methods {
            static fn GetSerializationEventsForType(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Serialization::SerializationEvents>;
        }
    }
}
