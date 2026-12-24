use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HydraulicCarJumpEffect")]
cordl_type! {
    #[il2cpp("", "HydraulicCarJumpEffect", feature = "HydraulicCarJumpEffect")]
    class HydraulicCarJumpEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _event: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _eventValues: __il::Gc<__il::Il2CppArray<i32>>,
            pub _impulse: crate::UnityEngine::Vector3,
            pub _randomness: f32,
            pub _position: crate::UnityEngine::Vector3,
            pub _minDelayBetweenEvents: f32,
            pub _rigidbody: __il::Gc<crate::UnityEngine::Rigidbody>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _lastEventTime: f32,
            pub _eventValuesHashSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            inst fn Awake();
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnInject();
            inst fn TrySubscribe();
            inst fn TryUnsubscribe();
            inst fn _ctor() = ".ctor";
        }
    }
}
