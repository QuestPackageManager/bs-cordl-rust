use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+IntegratedSubsystemDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegratedSubsystemDescriptor", feature = "UnityEngine+IntegratedSubsystemDescriptor")]
    class IntegratedSubsystemDescriptor: __il::Il2CppObject, contract = IntegratedSubsystemDescriptor_Methods {
        implements {
            crate::UnityEngine::ISubsystemDescriptor,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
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
