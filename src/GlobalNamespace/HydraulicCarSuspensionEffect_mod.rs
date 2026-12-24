use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HydraulicCarSuspensionEffect")]
cordl_type! {
    #[il2cpp("", "HydraulicCarSuspensionEffect", feature = "HydraulicCarSuspensionEffect")]
    class HydraulicCarSuspensionEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _contractEvent: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _contractEventValues: __il::Gc<__il::Il2CppArray<i32>>,
            pub _expandEvent: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _expandEventValues: __il::Gc<__il::Il2CppArray<i32>>,
            pub _springJoint: __il::Gc<crate::UnityEngine::SpringJoint>,
            pub _contractDistance: f32,
            pub _expandDistance: f32,
            pub _rigidbody: __il::Gc<crate::UnityEngine::Rigidbody>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _contractEventValuesHashSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub _expandEventValuesHashSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub _contractBeatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _expandBeatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            inst fn Awake();
            inst fn HandleContractBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            inst fn HandleExpandBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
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
