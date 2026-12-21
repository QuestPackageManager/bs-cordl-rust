use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightProbesQuery")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightProbesQuery", feature = "UnityEngine+LightProbesQuery")]
    struct LightProbesQuery {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_LightProbeContextWrapper: crate::System::IntPtr,
            pub m_AllocatorLabel: crate::Unity::Collections::Allocator,
        }
        types {
            #[cfg(feature = "UnityEngine+LightProbesQuery+LightProbesQueryDispose")]
            pub LightProbesQueryDispose = crate::UnityEngine::LightProbesQuery_LightProbesQueryDispose;
            #[cfg(feature = "UnityEngine+LightProbesQuery+LightProbesQueryDisposeJob")]
            pub LightProbesQueryDisposeJob = crate::UnityEngine::LightProbesQuery_LightProbesQueryDisposeJob;
        }
        methods {
            static fn CalculateInterpolatedLightAndOcclusionProbes_IntPtr_IntPtr_IntPtr_IntPtr_IntPtr_i32_1(lightProbeContextWrapper: crate::System::IntPtr, positions: crate::System::IntPtr, tetrahedronIndices: crate::System::IntPtr, lightProbes: crate::System::IntPtr, occlusionProbes: crate::System::IntPtr, count: i32) = "CalculateInterpolatedLightAndOcclusionProbes";
            inst fn CalculateInterpolatedLightAndOcclusionProbes_NativeArray_1_NativeArray_1_NativeArray_1_NativeArray_1_0(positions: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>, tetrahedronIndices: crate::Unity::Collections::NativeArray_1<i32>, lightProbes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::SphericalHarmonicsL2>, occlusionProbes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector4>) = "CalculateInterpolatedLightAndOcclusionProbes";
            static fn Create() -> crate::System::IntPtr;
            static fn Destroy(lightProbeContextWrapper: crate::System::IntPtr);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn _ctor(allocator: crate::Unity::Collections::Allocator) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LightProbesQuery+LightProbesQueryDispose")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightProbesQuery/LightProbesQueryDispose", feature = "UnityEngine+LightProbesQuery+LightProbesQueryDispose")]
    struct LightProbesQuery_LightProbesQueryDispose {
        fields {
            pub m_LightProbeContextWrapper: crate::System::IntPtr,
        }
        methods {
            inst fn Dispose();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LightProbesQuery+LightProbesQueryDisposeJob")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightProbesQuery/LightProbesQueryDisposeJob", feature = "UnityEngine+LightProbesQuery+LightProbesQueryDisposeJob")]
    struct LightProbesQuery_LightProbesQueryDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::UnityEngine::LightProbesQuery_LightProbesQueryDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
