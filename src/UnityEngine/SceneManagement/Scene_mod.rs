use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SceneManagement+Scene")]
cordl_type! {
    #[il2cpp("UnityEngine.SceneManagement", "Scene", feature = "UnityEngine+SceneManagement+Scene")]
    struct Scene {
        fields {
            pub m_Handle: i32,
        }
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetGUIDInternal(sceneHandle: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetGUIDInternal_Injected(sceneHandle: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            virtual(2) fn GetHashCode() -> i32;
            static fn GetIsLoadedInternal(sceneHandle: i32) -> bool;
            static fn GetNameInternal(sceneHandle: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetNameInternal_Injected(sceneHandle: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetPathInternal(sceneHandle: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetPathInternal_Injected(sceneHandle: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetRootCountInternal(sceneHandle: i32) -> i32;
            static fn GetRootGameObjectsInternal(sceneHandle: i32, resultRootList: __il::Gc<__il::Il2CppObject>);
            inst fn GetRootGameObjects_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>> = "GetRootGameObjects";
            inst fn GetRootGameObjects_List_1_1(rootGameObjects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GameObject>>>) = "GetRootGameObjects";
            inst fn IsValid() -> bool;
            static fn IsValidInternal(sceneHandle: i32) -> bool;
            inst fn get_guid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_handle() -> i32;
            inst fn get_isLoaded() -> bool;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_rootCount() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::SceneManagement::Scene, rhs: crate::UnityEngine::SceneManagement::Scene) -> bool;
        }
    }
}
