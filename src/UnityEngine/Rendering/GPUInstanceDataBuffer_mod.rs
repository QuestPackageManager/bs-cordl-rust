use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBuffer", feature = "UnityEngine+Rendering+GPUInstanceDataBuffer")]
    class GPUInstanceDataBuffer: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub instanceNumInfo: crate::UnityEngine::Rendering::InstanceNumInfo,
            pub instancesNumPrefixSum: crate::Unity::Collections::NativeArray_1<i32>,
            pub instancesSpan: crate::Unity::Collections::NativeArray_1<i32>,
            pub byteSize: i32,
            pub perInstanceComponentCount: i32,
            pub version: i32,
            pub layoutVersion: i32,
            pub gpuBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub validComponentsIndicesGpuBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub componentAddressesGpuBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub componentInstanceIndexRangesGpuBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub componentByteCountsGpuBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub descriptions: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceComponentDesc>,
            pub defaultMetadata: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::MetadataValue>,
            pub gpuBufferComponentAddress: crate::Unity::Collections::NativeArray_1<i32>,
            pub nameToMetadataMap: crate::Unity::Collections::NativeParallelHashMap_2<i32, i32>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+GPUInstanceDataBuffer+ConvertCPUInstancesToGPUInstancesJob")]
            pub ConvertCPUInstancesToGPUInstancesJob = crate::UnityEngine::Rendering::GPUInstanceDataBuffer_ConvertCPUInstancesToGPUInstancesJob;
            #[cfg(feature = "UnityEngine+Rendering+GPUInstanceDataBuffer+ReadOnly")]
            pub ReadOnly = crate::UnityEngine::Rendering::GPUInstanceDataBuffer_ReadOnly;
        }
        methods {
            inst fn AsReadOnly() -> crate::UnityEngine::Rendering::GPUInstanceDataBuffer_ReadOnly;
            inst fn CPUInstanceArrayToGPUInstanceArray(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, gpuInstanceIndices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>);
            static fn CPUInstanceToGPUInstance_ByRef_InstanceHandle0(instancesNumPrefixSum: __il::ByRef<crate::Unity::Collections::NativeArray_1<i32>>, instance: crate::UnityEngine::Rendering::InstanceHandle) -> crate::UnityEngine::Rendering::GPUInstanceIndex = "CPUInstanceToGPUInstance";
            inst fn CPUInstanceToGPUInstance_InstanceHandle1(instance: crate::UnityEngine::Rendering::InstanceHandle) -> crate::UnityEngine::Rendering::GPUInstanceIndex = "CPUInstanceToGPUInstance";
            inst fn Dispose();
            inst fn GPUInstanceToCPUInstance(gpuInstanceIndex: crate::UnityEngine::Rendering::GPUInstanceIndex) -> crate::UnityEngine::Rendering::InstanceHandle;
            inst fn GetGpuAddress_Il2CppString0(strName: __il::Gc<__il::Il2CppString>, assertOnFail: bool) -> i32 = "GetGpuAddress";
            inst fn GetGpuAddress_i32_1(propertyID: i32, assertOnFail: bool) -> i32 = "GetGpuAddress";
            inst fn GetPropertyIndex(propertyID: i32, assertOnFail: bool) -> i32;
            ctor fn New();
            static fn NextVersion() -> i32;
            inst fn _ctor() = ".ctor";
            inst fn get_valid() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBuffer+ConvertCPUInstancesToGPUInstancesJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBuffer/ConvertCPUInstancesToGPUInstancesJob", feature = "UnityEngine+Rendering+GPUInstanceDataBuffer+ConvertCPUInstancesToGPUInstancesJob")]
    struct GPUInstanceDataBuffer_ConvertCPUInstancesToGPUInstancesJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub instancesNumPrefixSum: crate::Unity::Collections::NativeArray_1<i32>,
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub gpuInstanceIndices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>,
        }
        consts {
            k_BatchSize: i32 = 512i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBuffer+ReadOnly")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBuffer/ReadOnly", feature = "UnityEngine+Rendering+GPUInstanceDataBuffer+ReadOnly")]
    struct GPUInstanceDataBuffer_ReadOnly {
        fields {
            pub instancesNumPrefixSum: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn CPUInstanceArrayToGPUInstanceArray(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, gpuInstanceIndices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>);
            inst fn CPUInstanceToGPUInstance(instance: crate::UnityEngine::Rendering::InstanceHandle) -> crate::UnityEngine::Rendering::GPUInstanceIndex;
            inst fn _ctor(buffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>) = ".ctor";
        }
    }
}
