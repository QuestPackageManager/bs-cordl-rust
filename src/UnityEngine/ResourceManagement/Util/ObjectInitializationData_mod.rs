use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+ObjectInitializationData")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "ObjectInitializationData", feature = "UnityEngine+ResourceManagement+Util+ObjectInitializationData")]
    struct ObjectInitializationData {
        fields {
            pub m_Id: __il::Gc<__il::Il2CppString>,
            pub m_ObjectType: crate::UnityEngine::ResourceManagement::Util::SerializedType,
            pub m_Data: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn CreateInstance<TObject>(idOverride: __il::Gc<__il::Il2CppString>) -> TObject;
            inst fn GetAsyncInitHandle(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, idOverride: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Data() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ObjectType() -> crate::UnityEngine::ResourceManagement::Util::SerializedType;
        }
    }
}
