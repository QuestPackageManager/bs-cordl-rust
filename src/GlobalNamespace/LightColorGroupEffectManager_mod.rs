use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightColorGroupEffectManager")]
cordl_type! {
    #[il2cpp("", "LightColorGroupEffectManager", feature = "LightColorGroupEffectManager")]
    class LightColorGroupEffectManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroup>>>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _colorBoostBeatmapDataCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _lightColorGroupEffects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightColorGroupEffect>>>,
        }
        methods {
            inst fn HandleColorBoostBeatmapEvent(eventData: __il::Gc<crate::GlobalNamespace::ColorBoostBeatmapEventData>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_lightGroups() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::GlobalNamespace::LightGroup>>>;
        }
    }
}
