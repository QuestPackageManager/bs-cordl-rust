use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+JointDrive")]
cordl_type! {
    #[il2cpp("UnityEngine", "JointDrive", feature = "UnityEngine+JointDrive")]
    struct JointDrive {
        fields {
            pub m_PositionSpring: f32,
            pub m_PositionDamper: f32,
            pub m_MaximumForce: f32,
            pub m_UseAcceleration: i32,
        }
        methods {
            inst fn get_maximumForce() -> f32;
            inst fn get_mode() -> crate::UnityEngine::JointDriveMode;
            inst fn get_positionDamper() -> f32;
            inst fn get_positionSpring() -> f32;
            inst fn get_useAcceleration() -> bool;
            inst fn set_maximumForce(value: f32);
            inst fn set_mode(value: crate::UnityEngine::JointDriveMode);
            inst fn set_positionDamper(value: f32);
            inst fn set_positionSpring(value: f32);
            inst fn set_useAcceleration(value: bool);
        }
    }
}
