use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MeshRendererSwitchEventEffect")]
cordl_type! {
    #[il2cpp("", "MeshRendererSwitchEventEffect", feature = "MeshRendererSwitchEventEffect")]
    class MeshRendererSwitchEventEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _beatmapEvent: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _deactivateOnBoostRenderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::MeshRenderer>>>,
            pub _activateOnBoostRenderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::MeshRenderer>>>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            inst fn HandleBeatmapEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn ToggleObjects(isBoostOn: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
