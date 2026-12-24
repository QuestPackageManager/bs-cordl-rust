use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ISafeSerializationData")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ISafeSerializationData", feature = "System+Runtime+Serialization+ISafeSerializationData")]
    interface ISafeSerializationData, contract = ISafeSerializationData_Methods {
        methods {
            virtual(0) fn CompleteDeserialization(deserialized: __il::Gc<__il::Il2CppObject>);
        }
    }
}
