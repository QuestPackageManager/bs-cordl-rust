use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AssetBundleUnloadOperation")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssetBundleUnloadOperation", feature = "UnityEngine+AssetBundleUnloadOperation")]
    class AssetBundleUnloadOperation: crate::UnityEngine::AsyncOperation {
        types {
            #[cfg(feature = "UnityEngine+AssetBundleUnloadOperation+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::AssetBundleUnloadOperation_BindingsMarshaller;
        }
        methods {
            ctor fn New(ptr: crate::System::IntPtr);
            inst fn WaitForCompletion();
            static fn WaitForCompletion_Injected(_unity_self: crate::System::IntPtr);
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AssetBundleUnloadOperation+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "AssetBundleUnloadOperation/BindingsMarshaller", feature = "UnityEngine+AssetBundleUnloadOperation+BindingsMarshaller")]
    class AssetBundleUnloadOperation_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToManaged(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::AssetBundleUnloadOperation>;
            static fn ConvertToNative(assetBundleUnloadOperation: __il::Gc<crate::UnityEngine::AssetBundleUnloadOperation>) -> crate::System::IntPtr;
        }
    }
}
