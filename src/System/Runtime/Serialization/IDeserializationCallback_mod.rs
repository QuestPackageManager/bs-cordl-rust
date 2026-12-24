use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IDeserializationCallback")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IDeserializationCallback", feature = "System+Runtime+Serialization+IDeserializationCallback")]
    interface IDeserializationCallback, contract = IDeserializationCallback_Methods {
        methods {
            virtual(0) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
        }
    }
}
