use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Exceptions+ProviderException")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Exceptions", "ProviderException", feature = "UnityEngine+ResourceManagement+Exceptions+ProviderException")]
    class ProviderException: crate::UnityEngine::ResourceManagement::Exceptions::OperationException {
        fields {
            pub _Location_k__BackingField: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>,
        }
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, innerException: __il::Gc<crate::System::Exception>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn get_Location() -> __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>;
        }
    }
}
