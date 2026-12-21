use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+Util+UnityUtil")]
cordl_type! {
    #[il2cpp("ModestTree.Util", "UnityUtil", feature = "ModestTree+Util+UnityUtil")]
    class UnityUtil: __il::Il2CppObject {
        methods {
            static fn GetAllGameObjects() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            static fn GetAllRootGameObjects() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            static fn GetComponentsInChildrenBottomUp(gameObject: __il::Gc<crate::UnityEngine::GameObject>, includeInactive: bool) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Component>>>;
            static fn GetComponentsInChildrenTopDown(gameObject: __il::Gc<crate::UnityEngine::GameObject>, includeInactive: bool) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Component>>>;
            static fn GetDepthLevel(transform: __il::Gc<crate::UnityEngine::Transform>) -> i32;
            static fn GetDirectChildren(obj: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            static fn GetDirectChildrenAndSelf(obj: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            static fn GetParents(transform: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Transform>>>;
            static fn GetParentsAndSelf(transform: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Transform>>>;
            static fn GetRootParentOrSelf(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn get_AllLoadedScenes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::SceneManagement::Scene>>;
            static fn get_AllScenes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::SceneManagement::Scene>>;
            static fn get_IsAltKeyDown() -> bool;
            static fn get_IsControlKeyDown() -> bool;
            static fn get_IsShiftKeyDown() -> bool;
            static fn get_WasAltKeyJustPressed() -> bool;
            static fn get_WasShiftKeyJustPressed() -> bool;
        }
    }
}
