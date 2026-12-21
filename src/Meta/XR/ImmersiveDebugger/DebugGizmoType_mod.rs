use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+DebugGizmoType")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "DebugGizmoType")]
    enum DebugGizmoType: i32 {
        Axis = 1i32,
        Box = 8i32,
        Cube = 6i32,
        Line = 3i32,
        Lines = 4i32,
        None = 0i32,
        Plane = 5i32,
        Point = 2i32,
        TopCenterBox = 7i32,
    }
}
