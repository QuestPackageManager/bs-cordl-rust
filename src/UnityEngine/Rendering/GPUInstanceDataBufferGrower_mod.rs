use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBufferGrower")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBufferGrower", feature = "UnityEngine+Rendering+GPUInstanceDataBufferGrower")]
    struct GPUInstanceDataBufferGrower {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_SrcBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>,
            pub m_DstBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+GPUInstanceDataBufferGrower+CopyInstancesKernelIDs")]
            pub CopyInstancesKernelIDs = crate::UnityEngine::Rendering::GPUInstanceDataBufferGrower_CopyInstancesKernelIDs;
            #[cfg(feature = "UnityEngine+Rendering+GPUInstanceDataBufferGrower+GPUResources")]
            pub GPUResources = crate::UnityEngine::Rendering::GPUInstanceDataBufferGrower_GPUResources;
        }
        methods {
            inst fn Dispose();
            inst fn SubmitToGpu(gpuResources: __il::ByRefMut<crate::UnityEngine::Rendering::GPUInstanceDataBufferGrower_GPUResources>) -> __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>;
            inst fn _ctor(sourceBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>, instanceNumInfo: __il::ByRef<crate::UnityEngine::Rendering::InstanceNumInfo>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBufferGrower+CopyInstancesKernelIDs"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBufferGrower/CopyInstancesKernelIDs", feature = "UnityEngine+Rendering+GPUInstanceDataBufferGrower+CopyInstancesKernelIDs")]
    class GPUInstanceDataBufferGrower_CopyInstancesKernelIDs: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBufferGrower+GPUResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBufferGrower/GPUResources", feature = "UnityEngine+Rendering+GPUInstanceDataBufferGrower+GPUResources")]
    struct GPUInstanceDataBufferGrower_GPUResources {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub cs: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelId: i32,
        }
        methods {
            inst fn CreateResources();
            inst fn Dispose();
            inst fn LoadShaders(resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>);
        }
    }
}
