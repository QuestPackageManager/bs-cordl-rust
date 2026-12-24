use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifiersPanelController")]
cordl_type! {
    #[il2cpp("", "GameplayModifiersPanelController", feature = "GameplayModifiersPanelController")]
    class GameplayModifiersPanelController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IRefreshable,
        }
        fields {
            pub _gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
            pub _totalMultiplierValueText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _maxRankValueText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _positiveColor: crate::UnityEngine::Color,
            pub _negativeColor: crate::UnityEngine::Color,
            pub didChangeGameplayModifiersEvent: __il::Gc<crate::System::Action>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub _gameplayModifierToggles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GameplayModifierToggle>>>,
            pub _changingGameplayModifierToggles: bool,
            pub _toggleForGameplayModifierParam: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>, __il::Gc<crate::UnityEngine::UI::Toggle>>>,
        }
        methods {
            inst fn Awake();
            inst fn GetToggleValueWithGameplayModifierParams(gameplayModifierParams: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>) -> bool;
            inst fn IRefreshable_Refresh() = "IRefreshable.Refresh";
            ctor fn New();
            inst fn OnDestroy();
            inst fn RefreshTotalMultiplierAndRankUI();
            inst fn SetData(newGameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn SetToggleValueWithGameplayModifierParams(gameplayModifierParams: __il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>, value: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeGameplayModifiersEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            inst fn remove_didChangeGameplayModifiersEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
