use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SafeSerializationEventArgs")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SafeSerializationEventArgs", feature = "System+Runtime+Serialization+SafeSerializationEventArgs")]
    class SafeSerializationEventArgs: crate::System::EventArgs {
        fields {
            pub m_streamingContext: crate::System::Runtime::Serialization::StreamingContext,
            pub m_serializedStates: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            ctor fn New(streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor(streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_SerializedStates() -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppObject>>>;
        }
    }
}
