use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IDataContractSurrogate")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IDataContractSurrogate", feature = "System+Runtime+Serialization+IDataContractSurrogate")]
    interface IDataContractSurrogate, contract = IDataContractSurrogate_Methods {
        methods {
            virtual(0) fn GetDataContractType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            virtual(2) fn GetDeserializedObject(obj: __il::Gc<__il::Il2CppObject>, targetType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(1) fn GetObjectToSerialize(obj: __il::Gc<__il::Il2CppObject>, targetType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
