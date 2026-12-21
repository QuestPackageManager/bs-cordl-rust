use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LeakCategory")]
cordl_type! {
    #[il2cpp("Unity.Collections", "LeakCategory")]
    enum LeakCategory: i32 {
        Invalid = 0i32,
        LightProbesQuery = 4i32,
        Malloc = 1i32,
        MeshDataArray = 6i32,
        NativeTest = 5i32,
        NavMeshQuery = 8i32,
        Persistent = 3i32,
        TempJob = 2i32,
        TransformAccessArray = 7i32,
    }
}
