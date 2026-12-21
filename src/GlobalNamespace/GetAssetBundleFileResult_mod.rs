use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GetAssetBundleFileResult")]
cordl_type! {
    #[il2cpp("", "GetAssetBundleFileResult", feature = "GetAssetBundleFileResult")]
    struct GetAssetBundleFileResult {
        fields {
            pub isError: bool,
            pub assetBundlePath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn Success(assetBundlePath: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::GetAssetBundleFileResult;
            inst fn _ctor(isError: bool, assetBundlePath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
