use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ArticulationJointType")]
cordl_type! {
    #[il2cpp("UnityEngine", "ArticulationJointType")]
    enum ArticulationJointType: i32 {
        FixedJoint = 0i32,
        PrismaticJoint = 1i32,
        RevoluteJoint = 2i32,
        SphericalJoint = 3i32,
    }
}
