use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+StrongNameKeyPair")]
cordl_type! {
    #[il2cpp("System.Reflection", "StrongNameKeyPair", feature = "System+Reflection+StrongNameKeyPair")]
    class StrongNameKeyPair: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _publicKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub _keyPairContainer: __il::Gc<__il::Il2CppString>,
            pub _keyPairExported: bool,
            pub _keyPairArray: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
