use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+ResourceManagerConfig")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "ResourceManagerConfig", feature = "UnityEngine+ResourceManagement+Util+ResourceManagerConfig")]
    class ResourceManagerConfig: __il::Il2CppObject {
        methods {
            static fn CreateArrayResult_Il2CppArray1<TObject>(allAssets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>) -> TObject = "CreateArrayResult";
            static fn CreateArrayResult_Type_Il2CppArray0(_cordl_type: __il::Gc<crate::System::Type>, allAssets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>) -> __il::Gc<crate::System::Array> = "CreateArrayResult";
            static fn CreateListResult_Il2CppArray1<TObject>(allAssets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>) -> TObject = "CreateListResult";
            static fn CreateListResult_Type_Il2CppArray0(_cordl_type: __il::Gc<crate::System::Type>, allAssets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>) -> __il::Gc<crate::System::Collections::IList> = "CreateListResult";
            static fn ExtractKeyAndSubKey(keyObj: __il::Gc<__il::Il2CppObject>, mainKey: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, subKey: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn IsInstance<T1, T2>() -> bool;
            static fn IsPathRemote(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn PlatformCanLoadLocallyFromUrlPath() -> bool;
            static fn ShouldPathUseWebRequest(path: __il::Gc<__il::Il2CppString>) -> bool;
            static fn StripQueryParameters(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
