use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderIntensityEffect")]
cordl_type! {
    #[il2cpp("", "SliderIntensityEffect", feature = "SliderIntensityEffect")]
    class SliderIntensityEffect: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _longSliderHeadIntensity: f32,
            pub _shortSliderHeadIntensity: f32,
            pub _tailIntensity: f32,
            pub _fadeOutDuration: f32,
            pub _stayOffDuration: f32,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _initData: __il::Gc<crate::GlobalNamespace::SliderIntensityEffect_InitData>,
            pub fadeInDidStartEvent: __il::Gc<crate::System::Action>,
            pub _coreIntensity: f32,
            pub _effectIntensity: f32,
            pub _sliderDuration: f32,
            pub _headIntensity: f32,
            pub _intensityCalculationDelegate: __il::Gc<crate::GlobalNamespace::SliderIntensityEffect_IntensityCalculationDelegate>,
            pub _dipEffectFadeElements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SliderIntensityEffect_FadeElement>>>,
            pub _fadeInEffectFadeElements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SliderIntensityEffect_FadeElement>>>,
        }
        types {
            #[cfg(feature = "SliderIntensityEffect+FadeElement")]
            pub FadeElement = crate::GlobalNamespace::SliderIntensityEffect_FadeElement;
            #[cfg(feature = "SliderIntensityEffect+InitData")]
            pub InitData = crate::GlobalNamespace::SliderIntensityEffect_InitData;
            #[cfg(feature = "SliderIntensityEffect+IntensityCalculationDelegate")]
            pub IntensityCalculationDelegate = crate::GlobalNamespace::SliderIntensityEffect_IntensityCalculationDelegate;
        }
        methods {
            inst fn Awake();
            inst fn Init(sliderDuration: f32, initialHalfJumpDuration: f32, startVisible: bool);
            inst fn ManualUpdate(timeSinceHeadNoteJump: f32, halfJumpDuration: f32);
            ctor fn New();
            inst fn ProcessEffectCoroutine(fadeElements: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::SliderIntensityEffect_FadeElement>>>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn StartIntensityDipEffect();
            inst fn StartIntensityFadeInEffect();
            inst fn _Awake_b__24_0() = "<Awake>b__24_0";
            inst fn _Awake_b__24_1() = "<Awake>b__24_1";
            inst fn _ctor() = ".ctor";
            inst fn add_fadeInDidStartEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_colorIntensity() -> f32;
            inst fn get_intensity() -> f32;
            inst fn remove_fadeInDidStartEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_SliderIntensityEffect+FadeElement")]
cordl_type! {
    #[il2cpp("", "SliderIntensityEffect/FadeElement", feature = "SliderIntensityEffect+FadeElement")]
    class SliderIntensityEffect_FadeElement: __il::Il2CppObject {
        fields {
            pub duration: f32,
            pub startIntensity: f32,
            pub endIntensity: f32,
            pub easeType: crate::GlobalNamespace::EaseType,
            pub startCallback: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New(easeType: crate::GlobalNamespace::EaseType, startIntensity: f32, endIntensity: f32, startCallback: __il::Gc<crate::System::Action>);
            inst fn _ctor(easeType: crate::GlobalNamespace::EaseType, startIntensity: f32, endIntensity: f32, startCallback: __il::Gc<crate::System::Action>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SliderIntensityEffect+InitData")]
cordl_type! {
    #[il2cpp("", "SliderIntensityEffect/InitData", feature = "SliderIntensityEffect+InitData")]
    class SliderIntensityEffect_InitData: __il::Il2CppObject {
        fields {
            pub sliderColorIntensity: f32,
            pub hapticFeedback: f32,
        }
        methods {
            ctor fn New(arcVisibilityType: crate::GlobalNamespace::ArcVisibilityType, hapticFeedbackEnabled: bool);
            inst fn _ctor(arcVisibilityType: crate::GlobalNamespace::ArcVisibilityType, hapticFeedbackEnabled: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SliderIntensityEffect+IntensityCalculationDelegate")]
cordl_type! {
    #[il2cpp("", "SliderIntensityEffect/IntensityCalculationDelegate", feature = "SliderIntensityEffect+IntensityCalculationDelegate")]
    class SliderIntensityEffect_IntensityCalculationDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(timeSinceLastSection: f32, timeSinceHeadNoteJump: f32, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> f32;
            virtual(13) fn Invoke(timeSinceLastSection: f32, timeSinceHeadNoteJump: f32) -> f32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
