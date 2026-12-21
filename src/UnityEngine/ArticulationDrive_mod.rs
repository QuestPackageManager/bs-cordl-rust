use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ArticulationDrive")]
cordl_type! {
    #[il2cpp("UnityEngine", "ArticulationDrive", feature = "UnityEngine+ArticulationDrive")]
    struct ArticulationDrive {
        fields {
            pub lowerLimit: f32,
            pub upperLimit: f32,
            pub stiffness: f32,
            pub damping: f32,
            pub forceLimit: f32,
            pub target: f32,
            pub targetVelocity: f32,
            pub driveType: crate::UnityEngine::ArticulationDriveType,
        }
    }
}
