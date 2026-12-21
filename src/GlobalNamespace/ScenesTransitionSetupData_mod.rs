use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "ScenesTransitionSetupData", feature = "ScenesTransitionSetupData")]
    class ScenesTransitionSetupData: __il::Il2CppObject {
        fields {
            pub _scenes_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _sceneSetupDataArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>,
        }
        methods {
            virtual(4) fn BeforeScenesWillBeActivatedAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Init_Il2CppArray0(newScenes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, sceneSetupData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>) = "Init";
            inst fn Init_Il2CppString1(scene: __il::Gc<__il::Il2CppString>, sceneSetupData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>) = "Init";
            inst fn InstallBindings(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New_0();
            ctor fn New_Il2CppArray_Il2CppArray2(scenes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, sceneSetupData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>);
            ctor fn New_Il2CppString_Il2CppArray1(scene: __il::Gc<__il::Il2CppString>, sceneSetupData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray2(scenes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, sceneSetupData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray1(scene: __il::Gc<__il::Il2CppString>, sceneSetupData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>) = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_scenes() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn set_scenes(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
