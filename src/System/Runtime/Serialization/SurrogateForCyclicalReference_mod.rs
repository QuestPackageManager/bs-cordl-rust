use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SurrogateForCyclicalReference")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SurrogateForCyclicalReference", feature = "System+Runtime+Serialization+SurrogateForCyclicalReference")]
    class SurrogateForCyclicalReference: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializationSurrogate,
        }
        fields {
            pub innerSurrogate: __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>,
        }
        methods {
            inst fn GetObjectData(obj: __il::Gc<__il::Il2CppObject>, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SetObjectData(obj: __il::Gc<__il::Il2CppObject>, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
