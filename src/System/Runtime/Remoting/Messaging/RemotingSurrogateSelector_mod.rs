use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+RemotingSurrogateSelector")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "RemotingSurrogateSelector", feature = "System+Runtime+Remoting+Messaging+RemotingSurrogateSelector")]
    class RemotingSurrogateSelector: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISurrogateSelector,
        }
        fields {
            pub _next: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>,
        }
        methods {
            virtual(5) fn GetSurrogate(_cordl_type: __il::Gc<crate::System::Type>, context: crate::System::Runtime::Serialization::StreamingContext, ssout: __il::ByRefMut<__il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>>) -> __il::Gc<crate::System::Runtime::Serialization::ISerializationSurrogate>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
