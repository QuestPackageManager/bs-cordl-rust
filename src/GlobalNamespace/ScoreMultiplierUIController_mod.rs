use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScoreMultiplierUIController")]
cordl_type! {
    #[il2cpp("", "ScoreMultiplierUIController", feature = "ScoreMultiplierUIController")]
    class ScoreMultiplierUIController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _multiplierTexts: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TextMeshProUGUI>>>,
            pub _multiplierProgressImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _multiplierAnimator: __il::Gc<crate::UnityEngine::Animator>,
            pub _scoreController: __il::Gc<crate::GlobalNamespace::IScoreController>,
            pub _prevMultiplier: i32,
            pub _multiplierIncreasedTriggerId: i32,
            pub _progressTarget: f32,
        }
        methods {
            inst fn HandleMultiplierDidChange(multiplier: i32, progress: f32);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn RegisterForEvents();
            inst fn Start();
            inst fn UnregisterFromEvents();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
