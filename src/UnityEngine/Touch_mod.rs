use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Touch")]
cordl_type! {
    #[il2cpp("UnityEngine", "Touch", feature = "UnityEngine+Touch")]
    struct Touch {
        fields {
            pub m_FingerId: i32,
            pub m_Position: crate::UnityEngine::Vector2,
            pub m_RawPosition: crate::UnityEngine::Vector2,
            pub m_PositionDelta: crate::UnityEngine::Vector2,
            pub m_TimeDelta: f32,
            pub m_TapCount: i32,
            pub m_Phase: crate::UnityEngine::TouchPhase,
            pub m_Type: crate::UnityEngine::TouchType,
            pub m_Pressure: f32,
            pub m_maximumPossiblePressure: f32,
            pub m_Radius: f32,
            pub m_RadiusVariance: f32,
            pub m_AltitudeAngle: f32,
            pub m_AzimuthAngle: f32,
        }
        methods {
            inst fn get_altitudeAngle() -> f32;
            inst fn get_azimuthAngle() -> f32;
            inst fn get_deltaPosition() -> crate::UnityEngine::Vector2;
            inst fn get_deltaTime() -> f32;
            inst fn get_fingerId() -> i32;
            inst fn get_maximumPossiblePressure() -> f32;
            inst fn get_phase() -> crate::UnityEngine::TouchPhase;
            inst fn get_position() -> crate::UnityEngine::Vector2;
            inst fn get_pressure() -> f32;
            inst fn get_radius() -> f32;
            inst fn get_radiusVariance() -> f32;
            inst fn get_rawPosition() -> crate::UnityEngine::Vector2;
            inst fn get_tapCount() -> i32;
            inst fn get_type() -> crate::UnityEngine::TouchType;
            inst fn set_deltaPosition(value: crate::UnityEngine::Vector2);
            inst fn set_position(value: crate::UnityEngine::Vector2);
            inst fn set_rawPosition(value: crate::UnityEngine::Vector2);
        }
    }
}
