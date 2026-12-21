use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Keyframe")]
cordl_type! {
    #[il2cpp("UnityEngine", "Keyframe", feature = "UnityEngine+Keyframe")]
    struct Keyframe {
        fields {
            pub m_Time: f32,
            pub m_Value: f32,
            pub m_InTangent: f32,
            pub m_OutTangent: f32,
            pub m_WeightedMode: i32,
            pub m_InWeight: f32,
            pub m_OutWeight: f32,
        }
        methods {
            inst fn _ctor_f32_f32_0(_cordl_time: f32, value: f32) = ".ctor";
            inst fn _ctor_f32_f32_1(_cordl_time: f32, value: f32, inTangent: f32, outTangent: f32) = ".ctor";
            inst fn get_inTangent() -> f32;
            inst fn get_inWeight() -> f32;
            inst fn get_outTangent() -> f32;
            inst fn get_outWeight() -> f32;
            inst fn get_time() -> f32;
            inst fn get_value() -> f32;
            inst fn get_weightedMode() -> crate::UnityEngine::WeightedMode;
            inst fn set_inTangent(value: f32);
            inst fn set_inWeight(value: f32);
            inst fn set_outTangent(value: f32);
            inst fn set_outWeight(value: f32);
            inst fn set_time(value: f32);
            inst fn set_value(value: f32);
            inst fn set_weightedMode(value: crate::UnityEngine::WeightedMode);
        }
    }
}
