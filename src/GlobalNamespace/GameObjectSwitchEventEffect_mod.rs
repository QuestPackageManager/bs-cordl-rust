use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameObjectSwitchEventEffect")]
cordl_type! {
    #[il2cpp("", "GameObjectSwitchEventEffect", feature = "GameObjectSwitchEventEffect")]
    class GameObjectSwitchEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _deactivateOnBoostObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _activateOnBoostObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::ColorBoostBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn ToggleObjects(isBoostOn: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
