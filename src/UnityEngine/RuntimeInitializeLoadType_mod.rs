use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RuntimeInitializeLoadType")]
cordl_type! {
    #[il2cpp("UnityEngine", "RuntimeInitializeLoadType")]
    enum RuntimeInitializeLoadType: i32 {
        AfterAssembliesLoaded = 2i32,
        AfterSceneLoad = 0i32,
        BeforeSceneLoad = 1i32,
        BeforeSplashScreen = 3i32,
        SubsystemRegistration = 4i32,
    }
}
