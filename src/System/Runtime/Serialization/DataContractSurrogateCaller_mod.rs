use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DataContractSurrogateCaller")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DataContractSurrogateCaller", feature = "System+Runtime+Serialization+DataContractSurrogateCaller")]
    class DataContractSurrogateCaller: __il::Il2CppObject {
        methods {
            static fn GetDataContractType(surrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetDeserializedObject(surrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>, obj: __il::Gc<__il::Il2CppObject>, objType: __il::Gc<crate::System::Type>, memberType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetObjectToSerialize(surrogate: __il::Gc<crate::System::Runtime::Serialization::IDataContractSurrogate>, obj: __il::Gc<__il::Il2CppObject>, objType: __il::Gc<crate::System::Type>, membertype: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
