use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+IntegrationLimits")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegrationLimits", feature = "UnityEngine+IntegrationLimits")]
    struct IntegrationLimits {
        fields {
            pub m_Joints: crate::UnityEngine::IntegrationLimits__m_Joints_e__FixedBuffer,
        }
        consts {
            JointTypeCount: i32 = 7i32;
        }
        types {
            #[cfg(feature = "UnityEngine+IntegrationLimits+_m_Joints_e__FixedBuffer")]
            pub _m_Joints_e__FixedBuffer = crate::UnityEngine::IntegrationLimits__m_Joints_e__FixedBuffer;
        }
        methods {
            inst fn GetJointLimit(jointType: crate::UnityEngine::ArticulationJointType) -> crate::UnityEngine::JointLimitRange;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+IntegrationLimits+_m_Joints_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "IntegrationLimits/<m_Joints>e__FixedBuffer", feature = "UnityEngine+IntegrationLimits+_m_Joints_e__FixedBuffer")]
    struct IntegrationLimits__m_Joints_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<52, u8>,
        }
    }
}
