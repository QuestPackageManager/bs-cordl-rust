use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+RemotingSurrogate")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "RemotingSurrogate", feature = "System+Runtime+Remoting+Messaging+RemotingSurrogate")]
    class RemotingSurrogate: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializationSurrogate,
        }
        methods {
            virtual(6) fn GetObjectData(obj: __il::Gc<__il::Il2CppObject>, si: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, sc: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New();
            virtual(7) fn SetObjectData(obj: __il::Gc<__il::Il2CppObject>, si: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, sc: crate::System::Runtime::Serialization::StreamingContext, selector: __il::Gc<crate::System::Runtime::Serialization::ISurrogateSelector>) -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor() = ".ctor";
        }
    }
}
