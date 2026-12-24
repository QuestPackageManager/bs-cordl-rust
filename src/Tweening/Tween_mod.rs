use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tweening+Tween")]
cordl_type! {
    #[il2cpp("Tweening", "Tween", feature = "Tweening+Tween")]
    class Tween: __il::Il2CppObject, contract = Tween_Methods {
        fields {
            pub onStart: __il::Gc<crate::System::Action>,
            pub onCompleted: __il::Gc<crate::System::Action>,
            pub onKilled: __il::Gc<crate::System::Action>,
            pub _progress: f32,
            pub _startTime: f32,
            pub _duration: f32,
            pub _loop: bool,
            pub _delay: f32,
            pub _isStarted: bool,
            pub _isKilled: bool,
            pub _easeType: crate::GlobalNamespace::EaseType,
            pub _animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
        }
        consts {
            kEpsilon: f32 = 0.001f32;
        }
        methods {
            inst fn EvaluateEasing(t: f32) -> f32;
            inst fn Kill();
            ctor fn New();
            inst fn Restart(startTime: f32);
            inst fn Resume();
            abstract(5) fn Sample(t: f32);
            inst fn SetStartTimeAndEndTime(startTime: f32, endTime: f32);
            abstract(4) fn Update(currentTime: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_animationCurve() -> __il::Gc<crate::UnityEngine::AnimationCurve>;
            inst fn get_delay() -> f32;
            inst fn get_duration() -> f32;
            inst fn get_easeType() -> crate::GlobalNamespace::EaseType;
            inst fn get_isActive() -> bool;
            inst fn get_isComplete() -> bool;
            inst fn get_isKilled() -> bool;
            inst fn get_isStarted() -> bool;
            inst fn get_loop() -> bool;
            inst fn get_progress() -> f32;
            inst fn get_startTime() -> f32;
            inst fn set_animationCurve(value: __il::Gc<crate::UnityEngine::AnimationCurve>);
            inst fn set_delay(value: f32);
            inst fn set_duration(value: f32);
            inst fn set_easeType(value: crate::GlobalNamespace::EaseType);
            inst fn set_loop(value: bool);
        }
    }
}
