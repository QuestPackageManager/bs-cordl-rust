use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+JointMotor")]
cordl_type! {
    #[il2cpp("UnityEngine", "JointMotor", feature = "UnityEngine+JointMotor")]
    struct JointMotor {
        fields {
            pub m_TargetVelocity: f32,
            pub m_Force: f32,
            pub m_FreeSpin: i32,
        }
        methods {
            inst fn get_force() -> f32;
            inst fn get_freeSpin() -> bool;
            inst fn get_targetVelocity() -> f32;
            inst fn set_force(value: f32);
            inst fn set_freeSpin(value: bool);
            inst fn set_targetVelocity(value: f32);
        }
    }
}
