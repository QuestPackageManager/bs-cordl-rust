use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AppInitSetupData")]
cordl_type! {
    #[il2cpp("", "AppInitSetupData", feature = "AppInitSetupData")]
    class AppInitSetupData: __il::Il2CppObject {
        fields {
            pub runMode: crate::GlobalNamespace::AppInitSetupData_RunMode,
        }
        types {
            #[cfg(feature = "AppInitSetupData+RunMode")]
            pub RunMode = crate::GlobalNamespace::AppInitSetupData_RunMode;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_AppInitSetupData+RunMode")]
cordl_type! {
    #[il2cpp("", "AppInitSetupData/RunMode")]
    enum AppInitSetupData_RunMode: i32 {
        Game = 0i32,
        PlayTest = 1i32,
    }
}
