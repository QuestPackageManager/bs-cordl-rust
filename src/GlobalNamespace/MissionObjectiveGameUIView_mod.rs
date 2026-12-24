use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionObjectiveGameUIView")]
cordl_type! {
    #[il2cpp("", "MissionObjectiveGameUIView", feature = "MissionObjectiveGameUIView")]
    class MissionObjectiveGameUIView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _notFailedIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _failedIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _notClearedIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _clearedIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _resultIcon: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _finalClearIconColor: crate::UnityEngine::Color,
            pub _finalFailIconColor: crate::UnityEngine::Color,
            pub _nonFinalIconColor: crate::UnityEngine::Color,
            pub _clearedPS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _numberOfParticles: i32,
            pub _nameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _valueText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _conditionText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _missionObjectiveChecker: __il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>,
        }
        methods {
            inst fn HandleMissionObjectiveCheckedValueDidChange(missionObjectiveChecker: __il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>);
            inst fn HandleMissionObjectiveStatusDidChange(missionObjectiveChecker: __il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>);
            ctor fn New();
            inst fn RefreshIcon();
            inst fn RefreshValue();
            inst fn SetMissionObjectiveChecker(missionObjectiveChecker: __il::Gc<crate::GlobalNamespace::MissionObjectiveChecker>);
            inst fn _ctor() = ".ctor";
        }
    }
}
