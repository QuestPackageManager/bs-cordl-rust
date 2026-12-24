use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ISurrogateSelector")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ISurrogateSelector", feature = "System+Runtime+Serialization+ISurrogateSelector")]
    interface ISurrogateSelector, contract = ISurrogateSelector_Methods {
        methods {
            virtual(0) fn GetSurrogate(_cordl_type: __il::Gc<crate::System::Type>, context: crate::System::Runtime::Serialization::StreamingContext, selector: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>>) -> __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>;
        }
    }
}
