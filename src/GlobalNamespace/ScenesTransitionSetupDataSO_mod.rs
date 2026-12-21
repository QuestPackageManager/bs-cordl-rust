use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "ScenesTransitionSetupDataSO", feature = "ScenesTransitionSetupDataSO")]
    class ScenesTransitionSetupDataSO: crate::GlobalNamespace::PersistentScriptableObject {
        fields {
            pub _scenes_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _sceneSetupDataArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>,
        }
        methods {
            virtual(5) fn BeforeScenesWillBeActivated();
            virtual(6) fn BeforeScenesWillBeActivatedAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Init_Il2CppArray0(newScenes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, sceneSetupData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>) = "Init";
            inst fn Init_Il2CppString1(scene: __il::Gc<__il::Il2CppString>, sceneSetupData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>) = "Init";
            inst fn InstallBindings(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_scenes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn set_scenes(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
