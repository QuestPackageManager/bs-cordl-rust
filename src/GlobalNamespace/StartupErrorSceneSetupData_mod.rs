use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StartupErrorSceneSetupData")]
cordl_type! {
    #[il2cpp("", "StartupErrorSceneSetupData", feature = "StartupErrorSceneSetupData")]
    class StartupErrorSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub titleKey: __il::Gc<__il::Il2CppString>,
            pub subtitleKey: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(titleKey: __il::Gc<__il::Il2CppString>, subtitleKey: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(titleKey: __il::Gc<__il::Il2CppString>, subtitleKey: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
