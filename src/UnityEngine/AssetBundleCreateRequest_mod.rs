use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AssetBundleCreateRequest")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssetBundleCreateRequest", feature = "UnityEngine+AssetBundleCreateRequest")]
    class AssetBundleCreateRequest: crate::UnityEngine::AsyncOperation {
        types {
            #[cfg(feature = "UnityEngine+AssetBundleCreateRequest+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::AssetBundleCreateRequest_BindingsMarshaller;
        }
        methods {
            ctor fn New(ptr: crate::System::IntPtr);
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_assetBundle() -> __il::Gc<crate::UnityEngine::AssetBundle>;
            static fn get_assetBundle_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AssetBundleCreateRequest+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssetBundleCreateRequest/BindingsMarshaller", feature = "UnityEngine+AssetBundleCreateRequest+BindingsMarshaller")]
    class AssetBundleCreateRequest_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToManaged(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::AssetBundleCreateRequest>;
            static fn ConvertToNative(assetBundleCreateRequest: __il::Gc<crate::UnityEngine::AssetBundleCreateRequest>) -> crate::System::IntPtr;
        }
    }
}
