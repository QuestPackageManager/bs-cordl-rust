use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VideoProjectionEffect")]
cordl_type! {
    #[il2cpp("", "VideoProjectionEffect", feature = "VideoProjectionEffect")]
    class VideoProjectionEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _videoProjectionDataModel: __il::Gc<crate::GlobalNamespace::VideoProjectionDataModelSO>,
            pub _videoPlayer: __il::Gc<crate::GlobalNamespace::SongTimeSyncedVideoPlayer>,
            pub _videoEventType: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _initData: __il::Gc<crate::GlobalNamespace::VideoProjectionEffect_InitData>,
            pub _environmentContext: crate::GlobalNamespace::EnvironmentContext,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _behavior: __il::Gc<crate::GlobalNamespace::VideoProjectionEffect_VideoProjectionBehavior>,
        }
        types {
            #[cfg(feature = "VideoProjectionEffect+BeatmapEditorVideoProjectionBehavior")]
            pub BeatmapEditorVideoProjectionBehavior = crate::GlobalNamespace::VideoProjectionEffect_BeatmapEditorVideoProjectionBehavior;
            #[cfg(feature = "VideoProjectionEffect+GameplayVideoProjectionBehavior")]
            pub GameplayVideoProjectionBehavior = crate::GlobalNamespace::VideoProjectionEffect_GameplayVideoProjectionBehavior;
            #[cfg(feature = "VideoProjectionEffect+InitData")]
            pub InitData = crate::GlobalNamespace::VideoProjectionEffect_InitData;
            #[cfg(feature = "VideoProjectionEffect+VideoProjectionBehavior")]
            pub VideoProjectionBehavior = crate::GlobalNamespace::VideoProjectionEffect_VideoProjectionBehavior;
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_VideoProjectionEffect+BeatmapEditorVideoProjectionBehavior")]
cordl_type! {
    #[il2cpp("", "VideoProjectionEffect/BeatmapEditorVideoProjectionBehavior", feature = "VideoProjectionEffect+BeatmapEditorVideoProjectionBehavior")]
    class VideoProjectionEffect_BeatmapEditorVideoProjectionBehavior: crate::GlobalNamespace::VideoProjectionEffect_VideoProjectionBehavior {
        fields {
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _callbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        methods {
            virtual(4) fn Dispose();
            inst fn HandleBeatmapEvent(data: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            ctor fn New(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, dataModel: __il::Gc<crate::GlobalNamespace::VideoProjectionDataModelSO>, videoPlayer: __il::Gc<crate::GlobalNamespace::SongTimeSyncedVideoPlayer>, videoEventType: crate::GlobalNamespace::BasicBeatmapEventType, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn _ctor(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, dataModel: __il::Gc<crate::GlobalNamespace::VideoProjectionDataModelSO>, videoPlayer: __il::Gc<crate::GlobalNamespace::SongTimeSyncedVideoPlayer>, videoEventType: crate::GlobalNamespace::BasicBeatmapEventType, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_VideoProjectionEffect+GameplayVideoProjectionBehavior")]
cordl_type! {
    #[il2cpp("", "VideoProjectionEffect/GameplayVideoProjectionBehavior", feature = "VideoProjectionEffect+GameplayVideoProjectionBehavior")]
    class VideoProjectionEffect_GameplayVideoProjectionBehavior: crate::GlobalNamespace::VideoProjectionEffect_VideoProjectionBehavior {
        methods {
            ctor fn New(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, dataModel: __il::Gc<crate::GlobalNamespace::VideoProjectionDataModelSO>, videoPlayer: __il::Gc<crate::GlobalNamespace::SongTimeSyncedVideoPlayer>, videoEventType: crate::GlobalNamespace::BasicBeatmapEventType, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn _ctor(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, dataModel: __il::Gc<crate::GlobalNamespace::VideoProjectionDataModelSO>, videoPlayer: __il::Gc<crate::GlobalNamespace::SongTimeSyncedVideoPlayer>, videoEventType: crate::GlobalNamespace::BasicBeatmapEventType, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_VideoProjectionEffect+InitData")]
cordl_type! {
    #[il2cpp("", "VideoProjectionEffect/InitData", feature = "VideoProjectionEffect+InitData")]
    class VideoProjectionEffect_InitData: __il::Il2CppObject {
        fields {
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
        }
        methods {
            ctor fn New(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn _ctor(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_VideoProjectionEffect+VideoProjectionBehavior")]
cordl_type! {
    #[il2cpp("", "VideoProjectionEffect/VideoProjectionBehavior", feature = "VideoProjectionEffect+VideoProjectionBehavior")]
    class VideoProjectionEffect_VideoProjectionBehavior: __il::Il2CppObject, contract = VideoProjectionEffect_VideoProjectionBehavior_Methods {
        fields {
            pub _coverLoaded: bool,
            pub _eventValue: i32,
            pub _videoClipHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::Video::VideoClip>>,
            pub _model: __il::Gc<crate::GlobalNamespace::VideoProjectionDataModelSO>,
            pub _videoPlayer: __il::Gc<crate::GlobalNamespace::SongTimeSyncedVideoPlayer>,
            pub _beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
        }
        methods {
            virtual(4) fn Dispose();
            inst fn LoadPreviewCoverAsset();
            inst fn LoadVideoFromModel(eventValue: i32);
            ctor fn New(dataModel: __il::Gc<crate::GlobalNamespace::VideoProjectionDataModelSO>, videoPlayer: __il::Gc<crate::GlobalNamespace::SongTimeSyncedVideoPlayer>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn UnloadCoverAsset();
            inst fn _ctor(dataModel: __il::Gc<crate::GlobalNamespace::VideoProjectionDataModelSO>, videoPlayer: __il::Gc<crate::GlobalNamespace::SongTimeSyncedVideoPlayer>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) = ".ctor";
        }
    }
}
