use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Resources")]
cordl_type! {
    #[il2cpp("UnityEngine", "Resources", feature = "UnityEngine+Resources")]
    class Resources: __il::Il2CppObject {
        methods {
            static fn ConvertObjects<T>(rawObjects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn EntityIdIsValid(entityId: crate::UnityEngine::EntityId) -> bool;
            static fn EntityIdIsValid_Injected(entityId: __il::ByRef<crate::UnityEngine::EntityId>) -> bool;
            static fn EntityIdToObject(entityId: crate::UnityEngine::EntityId) -> __il::Gc<crate::UnityEngine::Object>;
            static fn EntityIdToObject_Injected(entityId: __il::ByRef<crate::UnityEngine::EntityId>) -> crate::System::IntPtr;
            static fn FindObjectsOfTypeAll_1<T>() -> __il::Gc<__il::Il2CppArray<T>> = "FindObjectsOfTypeAll";
            static fn FindObjectsOfTypeAll_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>> = "FindObjectsOfTypeAll";
            static fn GetBuiltinResource_Il2CppString1<T>(path: __il::Gc<__il::Il2CppString>) -> T = "GetBuiltinResource";
            static fn GetBuiltinResource_Injected(_cordl_type: __il::Gc<crate::System::Type>, path: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            static fn GetBuiltinResource_Type_Il2CppString0(_cordl_type: __il::Gc<crate::System::Type>, path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Object> = "GetBuiltinResource";
            static fn LoadAll_Il2CppString1(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>> = "LoadAll";
            static fn LoadAll_Type0(path: __il::Gc<__il::Il2CppString>, systemTypeInstance: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>> = "LoadAll";
            static fn Load_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Object> = "Load";
            static fn Load_Il2CppString1<T>(path: __il::Gc<__il::Il2CppString>) -> T = "Load";
            static fn Load_Type2(path: __il::Gc<__il::Il2CppString>, systemTypeInstance: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Object> = "Load";
            static fn UnloadAsset(assetToUnload: __il::Gc<crate::UnityEngine::Object>);
            static fn UnloadUnusedAssets() -> __il::Gc<crate::UnityEngine::AsyncOperation>;
            static fn UnloadUnusedAssets_Injected() -> crate::System::IntPtr;
        }
    }
}
