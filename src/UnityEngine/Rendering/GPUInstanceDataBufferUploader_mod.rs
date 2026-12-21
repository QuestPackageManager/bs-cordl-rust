use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBufferUploader")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBufferUploader", feature = "UnityEngine+Rendering+GPUInstanceDataBufferUploader")]
    struct GPUInstanceDataBufferUploader {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_UintPerInstance: i32,
            pub m_Capacity: i32,
            pub m_InstanceCount: i32,
            pub m_ComponentIsInstanced: crate::Unity::Collections::NativeArray_1<bool>,
            pub m_ComponentDataIndex: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_DescriptionsUintSize: crate::Unity::Collections::NativeArray_1<i32>,
            pub m_TmpDataBuffer: crate::Unity::Collections::NativeArray_1<u32>,
            pub m_WritenComponentIndices: crate::Unity::Collections::NativeList_1<i32>,
            pub m_DummyArray: crate::Unity::Collections::NativeArray_1<i32>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+GPUInstanceDataBufferUploader+GPUResources")]
            pub GPUResources = crate::UnityEngine::Rendering::GPUInstanceDataBufferUploader_GPUResources;
            #[cfg(feature = "UnityEngine+Rendering+GPUInstanceDataBufferUploader+UploadKernelIDs")]
            pub UploadKernelIDs = crate::UnityEngine::Rendering::GPUInstanceDataBufferUploader_UploadKernelIDs;
            #[cfg(feature = "UnityEngine+Rendering+GPUInstanceDataBufferUploader+WriteInstanceDataParameterJob")]
            pub WriteInstanceDataParameterJob = crate::UnityEngine::Rendering::GPUInstanceDataBufferUploader_WriteInstanceDataParameterJob;
        }
        methods {
            inst fn AllocateUploadHandles(handlesLength: i32);
            inst fn Dispose();
            inst fn GetParamUIntOffset(parameterIndex: i32) -> i32;
            inst fn GetUIntPerInstance() -> i32;
            inst fn GetUploadBufferPtr() -> crate::System::IntPtr;
            inst fn PrepareParamWrite<T>(parameterIndex: i32) -> i32;
            inst fn SubmitToGpu_GPUInstanceDataBuffer_NativeArray_1_ByRefMut__cordl_bool0(instanceDataBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>, gpuInstanceIndices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>, gpuResources: __il::ByRefMut<crate::UnityEngine::Rendering::GPUInstanceDataBufferUploader_GPUResources>, submitOnlyWrittenParams: bool) = "SubmitToGpu";
            inst fn SubmitToGpu_GPUInstanceDataBuffer_NativeArray_1_ByRefMut__cordl_bool1(instanceDataBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>, instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, gpuResources: __il::ByRefMut<crate::UnityEngine::Rendering::GPUInstanceDataBufferUploader_GPUResources>, submitOnlyWrittenParams: bool) = "SubmitToGpu";
            inst fn WriteInstanceDataJob_NativeArray_1_1<T>(parameterIndex: i32, instanceData: crate::Unity::Collections::NativeArray_1<T>, gatherIndices: crate::Unity::Collections::NativeArray_1<i32>) -> crate::Unity::Jobs::JobHandle = "WriteInstanceDataJob";
            inst fn WriteInstanceDataJob_i32_NativeArray_1_0<T>(parameterIndex: i32, instanceData: crate::Unity::Collections::NativeArray_1<T>) -> crate::Unity::Jobs::JobHandle = "WriteInstanceDataJob";
            inst fn _ctor(descriptions: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceComponentDesc>>, capacity: i32, instanceType: crate::UnityEngine::Rendering::InstanceType) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBufferUploader+GPUResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBufferUploader/GPUResources", feature = "UnityEngine+Rendering+GPUInstanceDataBufferUploader+GPUResources")]
    struct GPUInstanceDataBufferUploader_GPUResources {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub instanceData: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub instanceIndices: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub inputComponentOffsets: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub validComponentIndices: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub cs: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub kernelId: i32,
            pub m_InstanceDataByteSize: i32,
            pub m_InstanceCount: i32,
            pub m_ComponentCounts: i32,
            pub m_ValidComponentIndicesCount: i32,
        }
        methods {
            inst fn CreateResources(newInstanceCount: i32, sizePerInstance: i32, newComponentCounts: i32, validComponentIndicesCount: i32);
            inst fn Dispose();
            inst fn LoadShaders(resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBufferUploader+UploadKernelIDs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBufferUploader/UploadKernelIDs", feature = "UnityEngine+Rendering+GPUInstanceDataBufferUploader+UploadKernelIDs")]
    class GPUInstanceDataBufferUploader_UploadKernelIDs: __il::Il2CppObject {}
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBufferUploader+WriteInstanceDataParameterJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBufferUploader/WriteInstanceDataParameterJob", feature = "UnityEngine+Rendering+GPUInstanceDataBufferUploader+WriteInstanceDataParameterJob")]
    struct GPUInstanceDataBufferUploader_WriteInstanceDataParameterJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub gatherData: bool,
            pub parameterIndex: i32,
            pub uintPerParameter: i32,
            pub uintPerInstance: i32,
            pub componentDataIndex: crate::Unity::Collections::NativeArray_1<i32>,
            pub gatherIndices: crate::Unity::Collections::NativeArray_1<i32>,
            pub instanceData: crate::Unity::Collections::NativeArray_1<u32>,
            pub tmpDataBuffer: crate::Unity::Collections::NativeArray_1<u32>,
        }
        consts {
            k_BatchSize: i32 = 512i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
