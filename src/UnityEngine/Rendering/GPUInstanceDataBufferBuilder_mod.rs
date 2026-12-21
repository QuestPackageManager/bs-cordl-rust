use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUInstanceDataBufferBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUInstanceDataBufferBuilder", feature = "UnityEngine+Rendering+GPUInstanceDataBufferBuilder")]
    struct GPUInstanceDataBufferBuilder {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Components: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUInstanceComponentDesc>,
        }
        methods {
            inst fn AddComponent__cordl_bool_InstanceType_InstanceComponentGroup0<T>(propertyID: i32, isOverriden: bool, isPerInstance: bool, instanceType: crate::UnityEngine::Rendering::InstanceType, componentGroup: crate::UnityEngine::Rendering::InstanceComponentGroup) = "AddComponent";
            inst fn AddComponent_i32__cordl_bool_InstanceType_InstanceComponentGroup1(propertyID: i32, isOverriden: bool, byteSize: i32, isPerInstance: bool, instanceType: crate::UnityEngine::Rendering::InstanceType, componentGroup: crate::UnityEngine::Rendering::InstanceComponentGroup) = "AddComponent";
            inst fn Build(instanceNumInfo: __il::ByRef<crate::UnityEngine::Rendering::InstanceNumInfo>) -> __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>;
            inst fn CreateMetadataValue(nameID: i32, gpuAddress: i32, isOverridden: bool) -> crate::UnityEngine::Rendering::MetadataValue;
            inst fn Dispose();
        }
    }
}
