use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+PersistentGpuArray_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "PersistentGpuArray`1", feature = "UnityEngine+Rendering+UnifiedRayTracing+PersistentGpuArray_1")]
    class PersistentGpuArray_1<Tstruct>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_SlotAllocator: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator,
            pub m_GpuBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_CpuList: crate::Unity::Collections::NativeArray_1<Tstruct>,
            pub m_Updates: __il::Gc<crate::System::Collections::BitArray>,
            pub m_gpuBufferDirty: bool,
            pub m_ElementCount: i32,
        }
        methods {
            inst fn Add_Tstruct0(element: Tstruct) -> crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation = "Add";
            inst fn Add_i32_1(elementCount: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation>> = "Add";
            inst fn Clear();
            inst fn Dispose();
            inst fn Get(allocation: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation) -> Tstruct;
            inst fn GetGpuBuffer(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) -> __il::Gc<crate::UnityEngine::ComputeBuffer>;
            inst fn Grow();
            inst fn ModifyForEach(lambda: __il::Gc<crate::System::Func_2<Tstruct, Tstruct>>);
            ctor fn New(initialSize: i32);
            inst fn Remove(allocation: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation);
            inst fn Set(allocation: crate::UnityEngine::Rendering::UnifiedRayTracing::BlockAllocator_Allocation, element: Tstruct);
            inst fn _ctor(initialSize: i32) = ".ctor";
            inst fn get_elementCount() -> i32;
        }
    }
}
