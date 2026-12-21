use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceAllocators")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceAllocators", feature = "UnityEngine+Rendering+InstanceAllocators")]
    struct InstanceAllocators {
        fields {
            pub m_InstanceAlloc_MeshRenderer: crate::UnityEngine::Rendering::InstanceAllocator,
            pub m_InstanceAlloc_SpeedTree: crate::UnityEngine::Rendering::InstanceAllocator,
            pub m_SharedInstanceAlloc: crate::UnityEngine::Rendering::InstanceAllocator,
        }
        methods {
            inst fn AllocateInstance(_cordl_type: crate::UnityEngine::Rendering::InstanceType) -> crate::UnityEngine::Rendering::InstanceHandle;
            inst fn AllocateSharedInstance() -> crate::UnityEngine::Rendering::SharedInstanceHandle;
            inst fn Dispose();
            inst fn FreeInstance(instance: crate::UnityEngine::Rendering::InstanceHandle);
            inst fn FreeSharedInstance(instance: crate::UnityEngine::Rendering::SharedInstanceHandle);
            inst fn GetInstanceAllocator(_cordl_type: crate::UnityEngine::Rendering::InstanceType) -> crate::UnityEngine::Rendering::InstanceAllocator;
            inst fn GetInstanceHandlesLength(_cordl_type: crate::UnityEngine::Rendering::InstanceType) -> i32;
            inst fn GetInstancesLength(_cordl_type: crate::UnityEngine::Rendering::InstanceType) -> i32;
            inst fn Initialize();
        }
    }
}
