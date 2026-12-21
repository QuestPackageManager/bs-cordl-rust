use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+FloatTween")]
cordl_type! {
    #[il2cpp("TMPro", "FloatTween", feature = "TMPro+FloatTween")]
    struct FloatTween {
        implements {
            crate::TMPro::ITweenValue,
        }
        fields {
            pub m_Target: __il::Gc<crate::TMPro::FloatTween_FloatTweenCallback>,
            pub m_StartValue: f32,
            pub m_TargetValue: f32,
            pub m_Duration: f32,
            pub m_IgnoreTimeScale: bool,
        }
        types {
            #[cfg(feature = "TMPro+FloatTween+FloatTweenCallback")]
            pub FloatTweenCallback = crate::TMPro::FloatTween_FloatTweenCallback;
        }
        methods {
            inst fn AddOnChangedCallback(callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<f32>>);
            inst fn GetDuration() -> f32;
            inst fn GetIgnoreTimescale() -> bool;
            inst fn TweenValue(floatPercentage: f32);
            inst fn ValidTarget() -> bool;
            inst fn get_duration() -> f32;
            inst fn get_ignoreTimeScale() -> bool;
            inst fn get_startValue() -> f32;
            inst fn get_targetValue() -> f32;
            inst fn set_duration(value: f32);
            inst fn set_ignoreTimeScale(value: bool);
            inst fn set_startValue(value: f32);
            inst fn set_targetValue(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+FloatTween+FloatTweenCallback")]
cordl_type! {
    #[il2cpp("TMPro", "FloatTween/FloatTweenCallback", feature = "TMPro+FloatTween+FloatTweenCallback")]
    class FloatTween_FloatTweenCallback: crate::UnityEngine::Events::UnityEvent_1<f32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
