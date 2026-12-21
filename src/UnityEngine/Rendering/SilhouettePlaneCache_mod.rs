use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SilhouettePlaneCache")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SilhouettePlaneCache", feature = "UnityEngine+Rendering+SilhouettePlaneCache")]
    struct SilhouettePlaneCache {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_SubviewIDToIndexMap: crate::Unity::Collections::NativeParallelHashMap_2<i32, i32>,
            pub m_SlotFreeList: crate::Unity::Collections::NativeList_1<i32>,
            pub m_Slots: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::SilhouettePlaneCache_Slot>,
            pub m_PlaneStorage: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Plane>,
        }
        consts {
            kMaxSilhouettePlanes: i32 = 6i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+SilhouettePlaneCache+Slot")]
            pub Slot = crate::UnityEngine::Rendering::SilhouettePlaneCache_Slot;
        }
        methods {
            inst fn Dispose();
            inst fn FreeUnusedSlots(frameIndex: i32, maximumAge: i32);
            inst fn GetSubArray(viewInstanceID: i32) -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>;
            inst fn Init();
            inst fn Update(viewInstanceID: i32, planes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>, frameIndex: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SilhouettePlaneCache+Slot")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SilhouettePlaneCache/Slot", feature = "UnityEngine+Rendering+SilhouettePlaneCache+Slot")]
    struct SilhouettePlaneCache_Slot {
        fields {
            pub isActive: bool,
            pub viewInstanceID: i32,
            pub planeCount: i32,
            pub lastUsedFrameIndex: i32,
        }
        methods {
            inst fn _ctor(viewInstanceID: i32, planeCount: i32, frameIndex: i32) = ".ctor";
        }
    }
}
