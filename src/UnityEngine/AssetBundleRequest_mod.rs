use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AssetBundleRequest")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssetBundleRequest", feature = "UnityEngine+AssetBundleRequest")]
    class AssetBundleRequest: crate::UnityEngine::ResourceRequest {
        types {
            #[cfg(feature = "UnityEngine+AssetBundleRequest+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::AssetBundleRequest_BindingsMarshaller;
        }
        methods {
            virtual(4) fn GetResult() -> __il::Gc<crate::UnityEngine::Object>;
            static fn GetResult_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New(ptr: crate::System::IntPtr);
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_allAssets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            static fn get_allAssets_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            inst fn get_asset() -> __il::Gc<crate::UnityEngine::Object>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AssetBundleRequest+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssetBundleRequest/BindingsMarshaller", feature = "UnityEngine+AssetBundleRequest+BindingsMarshaller")]
    class AssetBundleRequest_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToManaged(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::AssetBundleRequest>;
            static fn ConvertToNative(request: __il::Gc<crate::UnityEngine::AssetBundleRequest>) -> crate::System::IntPtr;
        }
    }
}
