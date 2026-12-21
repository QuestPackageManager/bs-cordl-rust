use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AppInitScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "AppInitScenesTransitionSetupDataSO", feature = "AppInitScenesTransitionSetupDataSO")]
    class AppInitScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        consts {
            kGameInitSceneName: &'static str = "GameInit";
        }
        types {
            #[cfg(feature = "AppInitScenesTransitionSetupDataSO+AppInitOverrideStartType")]
            pub AppInitOverrideStartType = crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO_AppInitOverrideStartType;
            #[cfg(feature = "AppInitScenesTransitionSetupDataSO+AppInitSceneSetupData")]
            pub AppInitSceneSetupData = crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO_AppInitSceneSetupData;
        }
        methods {
            inst fn Init(appInitOverrideStartType: crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO_AppInitOverrideStartType);
            inst fn InitAsDefault();
            inst fn InitAsMultiSceneEditor();
            inst fn InitDirectlyToMenu();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_AppInitScenesTransitionSetupDataSO+AppInitOverrideStartType")]
cordl_type! {
    #[il2cpp("", "AppInitScenesTransitionSetupDataSO/AppInitOverrideStartType")]
    enum AppInitScenesTransitionSetupDataSO_AppInitOverrideStartType: i32 {
        Default = 1i32,
        DirectlyToMenu = 2i32,
        DoNotOverride = 0i32,
        MultiSceneEditor = 3i32,
    }
}
#[cfg(feature = "cordl_class_AppInitScenesTransitionSetupDataSO+AppInitSceneSetupData")]
cordl_type! {
    #[il2cpp("", "AppInitScenesTransitionSetupDataSO/AppInitSceneSetupData", feature = "AppInitScenesTransitionSetupDataSO+AppInitSceneSetupData")]
    class AppInitScenesTransitionSetupDataSO_AppInitSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub _appInitOverrideStartType_k__BackingField: crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO_AppInitOverrideStartType,
        }
        methods {
            ctor fn New(appInitOverrideStartType: crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO_AppInitOverrideStartType);
            inst fn _ctor(appInitOverrideStartType: crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO_AppInitOverrideStartType) = ".ctor";
            inst fn get_appInitOverrideStartType() -> crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO_AppInitOverrideStartType;
            inst fn set_appInitOverrideStartType(value: crate::GlobalNamespace::AppInitScenesTransitionSetupDataSO_AppInitOverrideStartType);
        }
    }
}
