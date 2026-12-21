use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StartupErrorSceneSetupData")]
cordl_type! {
    #[il2cpp("", "StartupErrorSceneSetupData", feature = "StartupErrorSceneSetupData")]
    class StartupErrorSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub title: __il::Gc<__il::Il2CppString>,
            pub subtitle: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(title: __il::Gc<__il::Il2CppString>, subtitle: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(title: __il::Gc<__il::Il2CppString>, subtitle: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
