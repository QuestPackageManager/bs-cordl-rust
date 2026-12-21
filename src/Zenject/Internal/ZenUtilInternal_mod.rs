use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Internal+ZenUtilInternal")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "ZenUtilInternal", feature = "Zenject+Internal+ZenUtilInternal")]
    class ZenUtilInternal: __il::Il2CppObject {
        methods {
            static fn AddStateMachineBehaviourAutoInjectersInScene(scene: crate::UnityEngine::SceneManagement::Scene);
            static fn AddStateMachineBehaviourAutoInjectersUnderGameObject(root: __il::Gc<crate::UnityEngine::GameObject>);
            static fn AreFunctionsEqual(left: __il::Gc<crate::System::Delegate>, right: __il::Gc<crate::System::Delegate>) -> bool;
            static fn GetAllSceneContexts() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::SceneContext>>>;
            static fn GetInheritanceDelta(derived: __il::Gc<crate::System::Type>, parent: __il::Gc<crate::System::Type>) -> i32;
            static fn GetInjectableMonoBehavioursInScene(scene: crate::UnityEngine::SceneManagement::Scene, monoBehaviours: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            static fn GetInjectableMonoBehavioursUnderGameObject(gameObject: __il::Gc<crate::UnityEngine::GameObject>, injectableComponents: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            static fn GetInjectableMonoBehavioursUnderGameObjectInternal(gameObject: __il::Gc<crate::UnityEngine::GameObject>, injectableComponents: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            static fn GetRootGameObjects(scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            static fn IsInjectableMonoBehaviourType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsNull(obj: __il::Gc<__il::Il2CppObject>) -> bool;
        }
    }
}
