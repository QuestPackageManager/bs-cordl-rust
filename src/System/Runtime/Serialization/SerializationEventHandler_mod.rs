use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SerializationEventHandler")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SerializationEventHandler", feature = "System+Runtime+Serialization+SerializationEventHandler")]
    class SerializationEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
