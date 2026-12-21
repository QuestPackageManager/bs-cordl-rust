use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+ColorTween")]
cordl_type! {
    #[il2cpp("TMPro", "ColorTween", feature = "TMPro+ColorTween")]
    struct ColorTween {
        implements {
            crate::TMPro::ITweenValue,
        }
        fields {
            pub m_Target: __il::Gc<crate::TMPro::ColorTween_ColorTweenCallback>,
            pub m_StartColor: crate::UnityEngine::Color,
            pub m_TargetColor: crate::UnityEngine::Color,
            pub m_TweenMode: crate::TMPro::ColorTween_ColorTweenMode,
            pub m_Duration: f32,
            pub m_IgnoreTimeScale: bool,
        }
        types {
            #[cfg(feature = "TMPro+ColorTween+ColorTweenCallback")]
            pub ColorTweenCallback = crate::TMPro::ColorTween_ColorTweenCallback;
            #[cfg(feature = "TMPro+ColorTween+ColorTweenMode")]
            pub ColorTweenMode = crate::TMPro::ColorTween_ColorTweenMode;
        }
        methods {
            inst fn AddOnChangedCallback(callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<crate::UnityEngine::Color>>);
            inst fn GetDuration() -> f32;
            inst fn GetIgnoreTimescale() -> bool;
            inst fn TweenValue(floatPercentage: f32);
            inst fn ValidTarget() -> bool;
            inst fn get_duration() -> f32;
            inst fn get_ignoreTimeScale() -> bool;
            inst fn get_startColor() -> crate::UnityEngine::Color;
            inst fn get_targetColor() -> crate::UnityEngine::Color;
            inst fn get_tweenMode() -> crate::TMPro::ColorTween_ColorTweenMode;
            inst fn set_duration(value: f32);
            inst fn set_ignoreTimeScale(value: bool);
            inst fn set_startColor(value: crate::UnityEngine::Color);
            inst fn set_targetColor(value: crate::UnityEngine::Color);
            inst fn set_tweenMode(value: crate::TMPro::ColorTween_ColorTweenMode);
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+ColorTween+ColorTweenCallback")]
cordl_type! {
    #[il2cpp("TMPro", "ColorTween/ColorTweenCallback", feature = "TMPro+ColorTween+ColorTweenCallback")]
    class ColorTween_ColorTweenCallback: crate::UnityEngine::Events::UnityEvent_1<crate::UnityEngine::Color> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+ColorTween+ColorTweenMode")]
cordl_type! {
    #[il2cpp("TMPro", "ColorTween/ColorTweenMode")]
    enum ColorTween_ColorTweenMode: i32 {
        All = 0i32,
        Alpha = 2i32,
        RGB = 1i32,
    }
}
