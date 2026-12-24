use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SubsystemsImplementation+SubsystemDescriptorWithProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.SubsystemsImplementation", "SubsystemDescriptorWithProvider", feature = "UnityEngine+SubsystemsImplementation+SubsystemDescriptorWithProvider")]
    class SubsystemDescriptorWithProvider: __il::Il2CppObject, contract = SubsystemDescriptorWithProvider_Methods {
        implements {
            crate::UnityEngine::ISubsystemDescriptor,
        }
        fields {
            pub _id_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            abstract(6) fn CreateImpl() -> __il::Gc<crate::UnityEngine::ISubsystem>;
            ctor fn New();
            inst fn UnityEngine_ISubsystemDescriptor_Create() -> __il::Gc<crate::UnityEngine::ISubsystem> = "UnityEngine.ISubsystemDescriptor.Create";
            inst fn _ctor() = ".ctor";
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
