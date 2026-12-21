use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NodeStatePropertyType")]
cordl_type! {
    #[il2cpp("", "NodeStatePropertyType")]
    enum NodeStatePropertyType: i32 {
        Acceleration = 0i32,
        AngularAcceleration = 1i32,
        AngularVelocity = 3i32,
        Orientation = 5i32,
        Position = 4i32,
        Velocity = 2i32,
    }
}
