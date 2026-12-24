use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CoreGameHUDController")]
cordl_type! {
    #[il2cpp("", "CoreGameHUDController", feature = "CoreGameHUDController")]
    class CoreGameHUDController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _songProgressPanelGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _relativeScoreGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _immediateRankGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _energyPanelGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub _canvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
        }
        types {
            #[cfg(feature = "CoreGameHUDController+InitData")]
            pub InitData = crate::GlobalNamespace::CoreGameHUDController_InitData;
        }
        methods {
            inst fn Initialize(initData: __il::Gc<crate::GlobalNamespace::CoreGameHUDController_InitData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_energyPanelGo() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_immediateRankGo() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_relativeScoreGo() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_songProgressPanelGO() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn set_alpha(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_CoreGameHUDController+InitData")]
cordl_type! {
    #[il2cpp("", "CoreGameHUDController/InitData", feature = "CoreGameHUDController+InitData")]
    class CoreGameHUDController_InitData: __il::Il2CppObject {
        fields {
            pub hide: bool,
            pub showEnergyPanel: bool,
            pub advancedHUD: bool,
        }
        methods {
            ctor fn New(hide: bool, showEnergyPanel: bool, advancedHUD: bool);
            inst fn _ctor(hide: bool, showEnergyPanel: bool, advancedHUD: bool) = ".ctor";
        }
    }
}
