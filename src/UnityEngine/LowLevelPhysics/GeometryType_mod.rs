use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics+GeometryType")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics", "GeometryType")]
    enum GeometryType: i32 {
        Box = 3i32,
        Capsule = 2i32,
        ConvexMesh = 4i32,
        Invalid = -1i32,
        Sphere = 0i32,
        Terrain = 6i32,
        TriangleMesh = 5i32,
    }
}
