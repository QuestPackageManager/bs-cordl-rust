use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+CurveAnimation")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "CurveAnimation", feature = "BGLib+UnityExtension+BezierCurves+CurveAnimation")]
    class CurveAnimation: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _bezierCurve: __il::Gc<crate::BGLib::UnityExtension::BezierCurves::BaseBezierCurve>,
            pub _duration: f32,
            pub _delay: f32,
            pub _speedCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _playOnAwake: bool,
            pub _progress: f32,
            pub _previousProgress: f32,
            pub onStart: __il::Gc<crate::BGLib::UnityExtension::BezierCurves::CurveAnimation_CurveEvent>,
            pub afterDelay: __il::Gc<crate::BGLib::UnityExtension::BezierCurves::CurveAnimation_CurveEvent>,
            pub onIterate: __il::Gc<crate::BGLib::UnityExtension::BezierCurves::CurveAnimation_CurveEvent_1<crate::UnityEngine::Vector3>>,
            pub onFinish: __il::Gc<crate::BGLib::UnityExtension::BezierCurves::CurveAnimation_CurveEvent>,
            pub _isPlaying_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "BGLib+UnityExtension+BezierCurves+CurveAnimation+CurveEvent")]
            pub CurveEvent = crate::BGLib::UnityExtension::BezierCurves::CurveAnimation_CurveEvent;
            #[cfg(feature = "BGLib+UnityExtension+BezierCurves+CurveAnimation+CurveEvent_1")]
            pub CurveEvent_1<T> = crate::BGLib::UnityExtension::BezierCurves::CurveAnimation_CurveEvent_1<T>;
        }
        methods {
            inst fn Animate__cordl_bool0(withDelay: bool) -> __il::Gc<crate::System::Collections::IEnumerator> = "Animate";
            inst fn Animate_f32_1(t: f32) = "Animate";
            inst fn Awake();
            inst fn LateUpdate();
            ctor fn New();
            inst fn StartAnimation(withDelay: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_isPlaying() -> bool;
            inst fn set_isPlaying(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+CurveAnimation+CurveEvent")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "CurveAnimation/CurveEvent", feature = "BGLib+UnityExtension+BezierCurves+CurveAnimation+CurveEvent")]
    class CurveAnimation_CurveEvent: crate::UnityEngine::Events::UnityEvent {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+UnityExtension+BezierCurves+CurveAnimation+CurveEvent_1")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension.BezierCurves", "CurveAnimation/CurveEvent`1", feature = "BGLib+UnityExtension+BezierCurves+CurveAnimation+CurveEvent_1")]
    class CurveAnimation_CurveEvent_1<T>: crate::UnityEngine::Events::UnityEvent_1<T> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
