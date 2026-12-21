use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Exceptions+RemoteProviderException")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Exceptions", "RemoteProviderException", feature = "UnityEngine+ResourceManagement+Exceptions+RemoteProviderException")]
    class RemoteProviderException: crate::UnityEngine::ResourceManagement::Exceptions::ProviderException {
        fields {
            pub _WebRequestResult_k__BackingField: __il::Gc<crate::UnityEngine::ResourceManagement::Util::UnityWebRequestResult>,
        }
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, uwrResult: __il::Gc<crate::UnityEngine::ResourceManagement::Util::UnityWebRequestResult>, innerException: __il::Gc<crate::System::Exception>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, uwrResult: __il::Gc<crate::UnityEngine::ResourceManagement::Util::UnityWebRequestResult>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_WebRequestResult() -> __il::Gc<crate::UnityEngine::ResourceManagement::Util::UnityWebRequestResult>;
        }
    }
}
