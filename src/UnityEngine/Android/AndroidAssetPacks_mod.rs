use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidAssetPacks")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidAssetPacks", feature = "UnityEngine+Android+AndroidAssetPacks")]
    class AndroidAssetPacks: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Android+AndroidAssetPacks+AssetPackManagerDownloadStatusCallback")]
            pub AssetPackManagerDownloadStatusCallback = crate::UnityEngine::Android::AndroidAssetPacks_AssetPackManagerDownloadStatusCallback;
            #[cfg(feature = "UnityEngine+Android+AndroidAssetPacks+AssetPackManagerMobileDataConfirmationCallback")]
            pub AssetPackManagerMobileDataConfirmationCallback = crate::UnityEngine::Android::AndroidAssetPacks_AssetPackManagerMobileDataConfirmationCallback;
            #[cfg(feature = "UnityEngine+Android+AndroidAssetPacks+AssetPackManagerStatusQueryCallback")]
            pub AssetPackManagerStatusQueryCallback = crate::UnityEngine::Android::AndroidAssetPacks_AssetPackManagerStatusQueryCallback;
        }
        methods {
            static fn GetAssetPackManager() -> __il::Gc<crate::UnityEngine::AndroidJavaObject>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Android+AndroidAssetPacks+AssetPackManagerDownloadStatusCallback"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidAssetPacks/AssetPackManagerDownloadStatusCallback", feature = "UnityEngine+Android+AndroidAssetPacks+AssetPackManagerDownloadStatusCallback")]
    class AndroidAssetPacks_AssetPackManagerDownloadStatusCallback: crate::UnityEngine::AndroidJavaProxy {
        fields {
            pub m_Callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Android::AndroidAssetPackInfo>>>,
            pub m_AssetPacks: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::Android::AndroidAssetPackStatus>>,
        }
        methods {
            ctor fn New(callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Android::AndroidAssetPackInfo>>>, assetPacks: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Android::AndroidAssetPackInfo>>>, assetPacks: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn onStatusUpdate(assetPackName: __il::Gc<__il::Il2CppString>, assetPackStatus: i32, assetPackSize: i64, assetPackBytesDownloaded: i64, assetPackTransferProgress: i32, assetPackErrorCode: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Android+AndroidAssetPacks+AssetPackManagerMobileDataConfirmationCallback"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidAssetPacks/AssetPackManagerMobileDataConfirmationCallback", feature = "UnityEngine+Android+AndroidAssetPacks+AssetPackManagerMobileDataConfirmationCallback")]
    class AndroidAssetPacks_AssetPackManagerMobileDataConfirmationCallback: crate::UnityEngine::AndroidJavaProxy {
        fields {
            pub m_Callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Android::AndroidAssetPackUseMobileDataRequestResult>>>,
        }
        methods {
            ctor fn New(callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Android::AndroidAssetPackUseMobileDataRequestResult>>>);
            inst fn _ctor(callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Android::AndroidAssetPackUseMobileDataRequestResult>>>) = ".ctor";
            inst fn onMobileDataConfirmationResult(allowed: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Android+AndroidAssetPacks+AssetPackManagerStatusQueryCallback"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidAssetPacks/AssetPackManagerStatusQueryCallback", feature = "UnityEngine+Android+AndroidAssetPacks+AssetPackManagerStatusQueryCallback")]
    class AndroidAssetPacks_AssetPackManagerStatusQueryCallback: crate::UnityEngine::AndroidJavaProxy {
        fields {
            pub m_Callback: __il::Gc<crate::System::Action_2<u64, __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Android::AndroidAssetPackState>>>>>,
            pub m_AssetPackNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_States: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Android::AndroidAssetPackState>>>,
            pub m_Size: i64,
        }
        methods {
            ctor fn New(callback: __il::Gc<crate::System::Action_2<u64, __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Android::AndroidAssetPackState>>>>>, assetPacks: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(callback: __il::Gc<crate::System::Action_2<u64, __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Android::AndroidAssetPackState>>>>>, assetPacks: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn onStatusResult(totalBytes: i64, assetPackNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, assetPackStatuses: __il::Gc<__il::Il2CppArray<i32>>, assetPackErrorCodes: __il::Gc<__il::Il2CppArray<i32>>);
        }
    }
}
