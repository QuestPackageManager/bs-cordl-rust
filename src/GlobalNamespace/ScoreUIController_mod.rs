use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScoreUIController")]
cordl_type! {
    #[il2cpp("", "ScoreUIController", feature = "ScoreUIController")]
    class ScoreUIController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _scoreText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _scoreController: __il::Gc<crate::GlobalNamespace::IScoreController>,
            pub _initData: __il::Gc<crate::GlobalNamespace::ScoreUIController_InitData>,
            pub _stringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
        }
        consts {
            kMaxNumberOfDigits: i32 = 9i32;
        }
        types {
            #[cfg(feature = "ScoreUIController+InitData")]
            pub InitData = crate::GlobalNamespace::ScoreUIController_InitData;
            #[cfg(feature = "ScoreUIController+ScoreDisplayType")]
            pub ScoreDisplayType = crate::GlobalNamespace::ScoreUIController_ScoreDisplayType;
        }
        methods {
            static fn Append000Number(stringBuilder: __il::Gc<crate::System::Text::StringBuilder>, number: i32);
            inst fn HandleScoreDidChangeRealtime(multipliedScore: i32, modifiedScore: i32);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn RegisterForEvents();
            inst fn Start();
            inst fn UnregisterFromEvents();
            inst fn UpdateScore_i32_0(multipliedScore: i32, modifiedScore: i32) = "UpdateScore";
            inst fn UpdateScore_i32_1(displayScore: i32) = "UpdateScore";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ScoreUIController+InitData")]
cordl_type! {
    #[il2cpp("", "ScoreUIController/InitData", feature = "ScoreUIController+InitData")]
    class ScoreUIController_InitData: __il::Il2CppObject {
        fields {
            pub scoreDisplayType: crate::GlobalNamespace::ScoreUIController_ScoreDisplayType,
        }
        methods {
            ctor fn New(scoreDisplayType: crate::GlobalNamespace::ScoreUIController_ScoreDisplayType);
            inst fn _ctor(scoreDisplayType: crate::GlobalNamespace::ScoreUIController_ScoreDisplayType) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ScoreUIController+ScoreDisplayType")]
cordl_type! {
    #[il2cpp("", "ScoreUIController/ScoreDisplayType")]
    enum ScoreUIController_ScoreDisplayType: i32 {
        ModifiedScore = 1i32,
        MultipliedScore = 0i32,
    }
}
