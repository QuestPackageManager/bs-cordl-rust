use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VideoProjectionDataModelSO")]
cordl_type! {
    #[il2cpp("", "VideoProjectionDataModelSO", feature = "VideoProjectionDataModelSO")]
    class VideoProjectionDataModelSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _videoClipsWithId: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::VideoProjectionDataModelSO_VideoClipWithId>>>,
        }
        types {
            #[cfg(feature = "VideoProjectionDataModelSO+VideoClipWithId")]
            pub VideoClipWithId = crate::GlobalNamespace::VideoProjectionDataModelSO_VideoClipWithId;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_videoClipWithIds() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::VideoProjectionDataModelSO_VideoClipWithId>>>;
        }
    }
}
#[cfg(feature = "cordl_class_VideoProjectionDataModelSO+VideoClipWithId")]
cordl_type! {
    #[il2cpp("", "VideoProjectionDataModelSO/VideoClipWithId", feature = "VideoProjectionDataModelSO+VideoClipWithId")]
    class VideoProjectionDataModelSO_VideoClipWithId: __il::Il2CppObject {
        fields {
            pub _id: i32,
            pub _videoAssetReference: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReference>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_id() -> i32;
            inst fn get_videoAssetReference() -> __il::Gc<crate::UnityEngine::AddressableAssets::AssetReference>;
        }
    }
}
