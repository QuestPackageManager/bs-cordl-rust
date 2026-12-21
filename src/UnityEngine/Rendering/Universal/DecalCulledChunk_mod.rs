use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalCulledChunk")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalCulledChunk", feature = "UnityEngine+Rendering+Universal+DecalCulledChunk")]
    class DecalCulledChunk: crate::UnityEngine::Rendering::Universal::DecalChunk {
        fields {
            pub cameraPosition: crate::UnityEngine::Vector3,
            pub sceneCullingMask: u64,
            pub cullingMask: i32,
            pub cullingGroups: __il::Gc<crate::UnityEngine::CullingGroup>,
            pub visibleDecalIndexArray: __il::Gc<__il::Il2CppArray<i32>>,
            pub visibleDecalIndices: crate::Unity::Collections::NativeArray_1<i32>,
            pub visibleDecalCount: i32,
        }
        methods {
            virtual(8) fn Dispose();
            ctor fn New();
            virtual(6) fn RemoveAtSwapBack(entityIndex: i32);
            virtual(7) fn SetCapacity(newCapacity: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
