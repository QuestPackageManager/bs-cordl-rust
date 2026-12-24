use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameEnergyUIPanel")]
cordl_type! {
    #[il2cpp("", "GameEnergyUIPanel", feature = "GameEnergyUIPanel")]
    class GameEnergyUIPanel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _energyBar: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _playableDirector: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>,
            pub _batteryLifeSegmentPrefab: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _batterySegmentSeparatorWidth: f32,
            pub _batterySegmentHorizontalPadding: f32,
            pub _gameEnergyCounter: __il::Gc<crate::GlobalNamespace::IGameEnergyCounter>,
            pub _batteryLifeSegments: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Image>>>,
            pub _activeBatteryLifeSegmentsCount: i32,
            pub _energyBarRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
        }
        methods {
            inst fn CreateUIForBatteryEnergyType(batteryLives: i32);
            inst fn HandleGameEnergyCounterDidInit();
            inst fn HandleGameEnergyDidChange(energy: f32);
            inst fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn RefreshEnergyUI(energy: f32);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
