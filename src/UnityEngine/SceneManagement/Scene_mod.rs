use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SceneManagement+Scene")]
cordl_type! {
    #[il2cpp("UnityEngine.SceneManagement", "Scene", feature = "UnityEngine+SceneManagement+Scene")]
    struct Scene {
        fields {
            pub m_Handle: crate::UnityEngine::SceneManagement::SceneHandle,
        }
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetGUIDInternal(sceneHandle: crate::UnityEngine::SceneManagement::SceneHandle) -> __il::Gc<__il::Il2CppString>;
            static fn GetGUIDInternal_Injected(sceneHandle: __il::ByRef<crate::UnityEngine::SceneManagement::SceneHandle>, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            virtual(2) fn GetHashCode() -> i32;
            static fn GetIsLoadedInternal(sceneHandle: crate::UnityEngine::SceneManagement::SceneHandle) -> bool;
            static fn GetIsLoadedInternal_Injected(sceneHandle: __il::ByRef<crate::UnityEngine::SceneManagement::SceneHandle>) -> bool;
            static fn GetNameInternal(sceneHandle: crate::UnityEngine::SceneManagement::SceneHandle) -> __il::Gc<__il::Il2CppString>;
            static fn GetNameInternal_Injected(sceneHandle: __il::ByRef<crate::UnityEngine::SceneManagement::SceneHandle>, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetPathInternal(sceneHandle: crate::UnityEngine::SceneManagement::SceneHandle) -> __il::Gc<__il::Il2CppString>;
            static fn GetPathInternal_Injected(sceneHandle: __il::ByRef<crate::UnityEngine::SceneManagement::SceneHandle>, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetRootCountInternal(sceneHandle: crate::UnityEngine::SceneManagement::SceneHandle) -> i32;
            static fn GetRootCountInternal_Injected(sceneHandle: __il::ByRef<crate::UnityEngine::SceneManagement::SceneHandle>) -> i32;
            static fn GetRootGameObjectsInternal(sceneHandle: crate::UnityEngine::SceneManagement::SceneHandle, resultRootList: __il::Gc<__il::Il2CppObject>);
            static fn GetRootGameObjectsInternal_Injected(sceneHandle: __il::ByRef<crate::UnityEngine::SceneManagement::SceneHandle>, resultRootList: __il::Gc<__il::Il2CppObject>);
            inst fn GetRootGameObjects_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>> = "GetRootGameObjects";
            inst fn GetRootGameObjects_List_1_1(rootGameObjects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GameObject>>>) = "GetRootGameObjects";
            inst fn IsValid() -> bool;
            static fn IsValidInternal(sceneHandle: crate::UnityEngine::SceneManagement::SceneHandle) -> bool;
            static fn IsValidInternal_Injected(sceneHandle: __il::ByRef<crate::UnityEngine::SceneManagement::SceneHandle>) -> bool;
            inst fn get_guid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_handle() -> crate::UnityEngine::SceneManagement::SceneHandle;
            inst fn get_isLoaded() -> bool;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_rootCount() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::SceneManagement::Scene, rhs: crate::UnityEngine::SceneManagement::Scene) -> bool;
        }
    }
}
