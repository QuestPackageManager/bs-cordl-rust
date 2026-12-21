use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+AssetReference")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AssetReference", feature = "UnityEngine+AddressableAssets+AssetReference")]
    class AssetReference: __il::Il2CppObject {
        implements {
            crate::UnityEngine::AddressableAssets::IKeyEvaluator,
        }
        fields {
            pub m_AssetGUID: __il::Gc<__il::Il2CppString>,
            pub m_SubObjectName: __il::Gc<__il::Il2CppString>,
            pub m_SubObjectType: __il::Gc<__il::Il2CppString>,
            pub m_Operation: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle,
        }
        methods {
            static fn CreateFailedOperation<T>() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<T>;
            virtual(16) fn InstantiateAsync_Transform__cordl_bool1(parent: __il::Gc<crate::UnityEngine::Transform>, instantiateInWorldSpace: bool) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>> = "InstantiateAsync";
            virtual(15) fn InstantiateAsync_Vector3_Quaternion_Transform0(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parent: __il::Gc<crate::UnityEngine::Transform>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>> = "InstantiateAsync";
            inst fn IsValid() -> bool;
            virtual(12) fn LoadAssetAsync<TObject>() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>;
            virtual(13) fn LoadSceneAsync(loadMode: crate::UnityEngine::SceneManagement::LoadSceneMode, activateOnLoad: bool, priority: i32) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>;
            ctor fn New_0();
            ctor fn New_Il2CppString1(guid: __il::Gc<__il::Il2CppString>);
            virtual(18) fn ReleaseAsset();
            virtual(19) fn ReleaseInstance(obj: __il::Gc<crate::UnityEngine::GameObject>);
            virtual(17) fn RuntimeKeyIsValid() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn UnLoadScene() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<crate::UnityEngine::ResourceManagement::ResourceProviders::SceneInstance>;
            virtual(21) fn ValidateAsset_Il2CppString1(path: __il::Gc<__il::Il2CppString>) -> bool = "ValidateAsset";
            virtual(20) fn ValidateAsset_Object0(obj: __il::Gc<crate::UnityEngine::Object>) -> bool = "ValidateAsset";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(guid: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(11) fn get_Asset() -> __il::Gc<crate::UnityEngine::Object>;
            virtual(7) fn get_AssetGUID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsDone() -> bool;
            inst fn get_OperationHandle() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle;
            virtual(6) fn get_RuntimeKey() -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn get_SubObjectName() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_SubObjectType() -> __il::Gc<crate::System::Type>;
            inst fn set_OperationHandle(value: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle);
            virtual(9) fn set_SubObjectName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
