use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+IntegratedSubsystemDescriptor_1")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegratedSubsystemDescriptor`1", feature = "UnityEngine+IntegratedSubsystemDescriptor_1")]
    class IntegratedSubsystemDescriptor_1<TSubsystem>: crate::UnityEngine::IntegratedSubsystemDescriptor {
        methods {
            inst fn Create() -> TSubsystem;
            virtual(6) fn CreateImpl() -> __il::Gc<crate::UnityEngine::ISubsystem>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
