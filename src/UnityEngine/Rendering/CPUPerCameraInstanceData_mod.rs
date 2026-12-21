use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CPUPerCameraInstanceData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CPUPerCameraInstanceData", feature = "UnityEngine+Rendering+CPUPerCameraInstanceData")]
    struct CPUPerCameraInstanceData {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub perCameraData: crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::CPUPerCameraInstanceData_PerCameraInstanceDataArrays>,
            pub m_StructData: crate::Unity::Collections::NativeArray_1<i32>,
        }
        consts {
            k_InvalidByteData: u8 = 255u8;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+CPUPerCameraInstanceData+PerCameraInstanceDataArrays")]
            pub PerCameraInstanceDataArrays = crate::UnityEngine::Rendering::CPUPerCameraInstanceData_PerCameraInstanceDataArrays;
        }
        methods {
            inst fn AllocateCameras(cameraIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn DeallocateCameras(cameraIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn Dispose();
            inst fn Grow(newCapacity: i32);
            inst fn IncreaseInstanceCount();
            inst fn Initialize(initCapacity: i32);
            inst fn Remove(index: i32);
            inst fn SetDefault(index: i32);
            inst fn get_cameraCount() -> i32;
            inst fn get_instancesCapacity() -> i32;
            inst fn get_instancesLength() -> i32;
            inst fn set_instancesCapacity(value: i32);
            inst fn set_instancesLength(value: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+CPUPerCameraInstanceData+PerCameraInstanceDataArrays"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CPUPerCameraInstanceData/PerCameraInstanceDataArrays", feature = "UnityEngine+Rendering+CPUPerCameraInstanceData+PerCameraInstanceDataArrays")]
    struct CPUPerCameraInstanceData_PerCameraInstanceDataArrays {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub meshLods: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<u8>,
            pub crossFades: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<u8>,
        }
        methods {
            inst fn Dispose();
            inst fn Grow(previousCapacity: i32, newCapacity: i32);
            inst fn Remove(index: i32, lastIndex: i32);
            inst fn SetDefault(index: i32);
            inst fn _ctor(initCapacity: i32) = ".ctor";
            inst fn get_IsCreated() -> bool;
        }
    }
}
