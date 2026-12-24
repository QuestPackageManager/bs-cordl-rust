use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ISerializationSurrogate")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ISerializationSurrogate", feature = "System+Runtime+Serialization+ISerializationSurrogate")]
    interface ISerializationSurrogate, contract = ISerializationSurrogate_Methods {
        methods {
            virtual(0) fn GetObjectData(obj: __il::Gc<__il::Il2CppObject>, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(1) fn SetObjectData(obj: __il::Gc<__il::Il2CppObject>, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext, selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
