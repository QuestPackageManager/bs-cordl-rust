use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ISubsystemDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine", "ISubsystemDescriptor", feature = "UnityEngine+ISubsystemDescriptor")]
    interface ISubsystemDescriptor, contract = ISubsystemDescriptor_Methods {
        methods {
            virtual(1) fn Create() -> __il::Gc<crate::UnityEngine::ISubsystem>;
            virtual(0) fn get_id() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
