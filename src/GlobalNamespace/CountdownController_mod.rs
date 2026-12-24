use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CountdownController")]
cordl_type! {
    #[il2cpp("", "CountdownController", feature = "CountdownController")]
    class CountdownController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioSource: __il::Gc<crate::UnityEngine::AudioSource>,
            pub _countdownElementControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::CountdownElementController>>>,
            pub _timeProvider: __il::Gc<crate::GlobalNamespace::ITimeProvider>,
            pub _countdownEndTime: i64,
            pub _currentRemainingSecond: i32,
            pub _gongSounded: bool,
            pub _countdownRunning: bool,
            pub _countdownElementControllerQueue: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::GlobalNamespace::CountdownElementController>>>,
        }
        consts {
            kGongTime: i64 = 5000i64;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn StartCountdown(countdownEndTime: i64);
            inst fn StopCountdown();
            inst fn Update();
            inst fn UpdateCountdown(countdownEndTime: i64);
            inst fn _ctor() = ".ctor";
        }
    }
}
