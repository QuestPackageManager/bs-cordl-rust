use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SceneContextRegistry")]
cordl_type! {
    #[il2cpp("Zenject", "SceneContextRegistry", feature = "Zenject+SceneContextRegistry")]
    class SceneContextRegistry: __il::Il2CppObject {
        fields {
            pub _map: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::SceneManagement::Scene, __il::Gc<crate::Zenject::SceneContext>>>,
        }
        methods {
            inst fn Add(context: __il::Gc<crate::Zenject::SceneContext>);
            inst fn GetContainerForScene(scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn GetSceneContextForScene_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::SceneContext> = "GetSceneContextForScene";
            inst fn GetSceneContextForScene_Scene1(scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<crate::Zenject::SceneContext> = "GetSceneContextForScene";
            ctor fn New();
            inst fn Remove(context: __il::Gc<crate::Zenject::SceneContext>);
            inst fn TryGetContainerForScene(scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn TryGetSceneContextForScene_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::SceneContext> = "TryGetSceneContextForScene";
            inst fn TryGetSceneContextForScene_Scene1(scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<crate::Zenject::SceneContext> = "TryGetSceneContextForScene";
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            inst fn get_SceneContexts() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::SceneContext>>>;
        }
    }
}
