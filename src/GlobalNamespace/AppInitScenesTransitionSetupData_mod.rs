use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AppInitScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "AppInitScenesTransitionSetupData", feature = "AppInitScenesTransitionSetupData")]
    class AppInitScenesTransitionSetupData: crate::GlobalNamespace::ScenesTransitionSetupData {
        consts {
            kGameInitSceneName: &'static str = "GameInit";
        }
        types {
            #[cfg(feature = "AppInitScenesTransitionSetupData+AppInitOverrideStartType")]
            pub AppInitOverrideStartType = crate::GlobalNamespace::AppInitScenesTransitionSetupData_AppInitOverrideStartType;
            #[cfg(feature = "AppInitScenesTransitionSetupData+AppInitSceneSetupData")]
            pub AppInitSceneSetupData = crate::GlobalNamespace::AppInitScenesTransitionSetupData_AppInitSceneSetupData;
        }
        methods {
            inst fn Init(appInitOverrideStartType: crate::GlobalNamespace::AppInitScenesTransitionSetupData_AppInitOverrideStartType);
            inst fn InitAsDefault();
            inst fn InitDirectlyToMenu();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_AppInitScenesTransitionSetupData+AppInitOverrideStartType")]
cordl_type! {
    #[il2cpp("", "AppInitScenesTransitionSetupData/AppInitOverrideStartType")]
    enum AppInitScenesTransitionSetupData_AppInitOverrideStartType: i32 {
        Default = 1i32,
        DirectlyToMenu = 2i32,
        DoNotOverride = 0i32,
    }
}
#[cfg(feature = "cordl_class_AppInitScenesTransitionSetupData+AppInitSceneSetupData")]
cordl_type! {
    #[il2cpp("", "AppInitScenesTransitionSetupData/AppInitSceneSetupData", feature = "AppInitScenesTransitionSetupData+AppInitSceneSetupData")]
    class AppInitScenesTransitionSetupData_AppInitSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub _appInitOverrideStartType_k__BackingField: crate::GlobalNamespace::AppInitScenesTransitionSetupData_AppInitOverrideStartType,
        }
        methods {
            ctor fn New(appInitOverrideStartType: crate::GlobalNamespace::AppInitScenesTransitionSetupData_AppInitOverrideStartType);
            inst fn _ctor(appInitOverrideStartType: crate::GlobalNamespace::AppInitScenesTransitionSetupData_AppInitOverrideStartType) = ".ctor";
            inst fn get_appInitOverrideStartType() -> crate::GlobalNamespace::AppInitScenesTransitionSetupData_AppInitOverrideStartType;
            inst fn set_appInitOverrideStartType(value: crate::GlobalNamespace::AppInitScenesTransitionSetupData_AppInitOverrideStartType);
        }
    }
}
