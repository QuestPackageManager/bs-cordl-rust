use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineAsset", feature = "UnityEngine+Timeline+TimelineAsset")]
    class TimelineAsset: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
            crate::UnityEngine::Timeline::IPropertyPreview,
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub m_Version: i32,
            pub m_Tracks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ScriptableObject>>>,
            pub m_FixedDuration: f64,
            pub m_CacheOutputTracks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>,
            pub m_CacheRootTracks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>,
            pub m_CacheFlattenedTracks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>,
            pub m_EditorSettings: __il::Gc<crate::UnityEngine::Timeline::TimelineAsset_EditorSettings>,
            pub m_DurationMode: crate::UnityEngine::Timeline::TimelineAsset_DurationMode,
            pub m_MarkerTrack: __il::Gc<crate::UnityEngine::Timeline::MarkerTrack>,
        }
        consts {
            k_LatestVersion: i32 = 0i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+TimelineAsset+DurationMode")]
            pub DurationMode = crate::UnityEngine::Timeline::TimelineAsset_DurationMode;
            #[cfg(feature = "UnityEngine+Timeline+TimelineAsset+EditorSettings")]
            pub EditorSettings = crate::UnityEngine::Timeline::TimelineAsset_EditorSettings;
            #[cfg(feature = "UnityEngine+Timeline+TimelineAsset+MediaType")]
            pub MediaType = crate::UnityEngine::Timeline::TimelineAsset_MediaType;
            #[cfg(feature = "UnityEngine+Timeline+TimelineAsset+TimelineAssetUpgrade")]
            pub TimelineAssetUpgrade = crate::UnityEngine::Timeline::TimelineAsset_TimelineAssetUpgrade;
            #[cfg(feature = "UnityEngine+Timeline+TimelineAsset+Versions")]
            pub Versions = crate::UnityEngine::Timeline::TimelineAsset_Versions;
        }
        methods {
            static fn AddSubTracksRecursive(track: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, allTracks: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>>);
            inst fn AddTrackInternal(track: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            inst fn AllocateTrack(trackAssetParent: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, trackName: __il::Gc<__il::Il2CppString>, trackType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset>;
            inst fn CalculateItemsDuration() -> crate::UnityEngine::Timeline::DiscreteTime;
            inst fn CreateMarkerTrack();
            virtual(6) fn CreatePlayable(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable;
            inst fn CreateTrack_3<T>() -> T = "CreateTrack";
            inst fn CreateTrack_Il2CppString2<T>(trackName: __il::Gc<__il::Il2CppString>) -> T = "CreateTrack";
            inst fn CreateTrack_TrackAsset_Il2CppString1<T>(parent: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, trackName: __il::Gc<__il::Il2CppString>) -> T = "CreateTrack";
            inst fn CreateTrack_Type_TrackAsset_Il2CppString0(_cordl_type: __il::Gc<crate::System::Type>, parent: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset> = "CreateTrack";
            inst fn DeleteClip(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>) -> bool;
            inst fn DeleteRecordedAnimation_TimelineClip1(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>) = "DeleteRecordedAnimation";
            inst fn DeleteRecordedAnimation_TrackAsset0(track: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>) = "DeleteRecordedAnimation";
            inst fn DeleteTrack(track: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>) -> bool;
            inst fn GatherProperties(director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>, driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>);
            inst fn GetOutputTrack(index: i32) -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset>;
            inst fn GetOutputTracks() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>;
            inst fn GetRootTrack(index: i32) -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset>;
            inst fn GetRootTracks() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>;
            static fn GetValidFrameRate(frameRate: f64) -> f64;
            inst fn Invalidate();
            inst fn MoveLastTrackBefore(asset: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            ctor fn New();
            inst fn OnValidate();
            inst fn RemoveMarkerTrack();
            inst fn RemoveTrack(track: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn UpdateFixedDurationWithItemsDuration();
            inst fn UpdateOutputTrackCache();
            inst fn UpdateRootTrackCache();
            inst fn UpgradeToLatestVersion();
            inst fn __internalAwake();
            inst fn _ctor() = ".ctor";
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
            virtual(7) fn get_duration() -> f64;
            inst fn get_durationMode() -> crate::UnityEngine::Timeline::TimelineAsset_DurationMode;
            inst fn get_editorSettings() -> __il::Gc<crate::UnityEngine::Timeline::TimelineAsset_EditorSettings>;
            inst fn get_fixedDuration() -> f64;
            inst fn get_flattenedTracks() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>;
            inst fn get_markerTrack() -> __il::Gc<crate::UnityEngine::Timeline::MarkerTrack>;
            inst fn get_outputTrackCount() -> i32;
            virtual(8) fn get_outputs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::PlayableBinding>>;
            inst fn get_rootTrackCount() -> i32;
            inst fn get_trackObjects() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ScriptableObject>>>;
            inst fn set_durationMode(value: crate::UnityEngine::Timeline::TimelineAsset_DurationMode);
            inst fn set_fixedDuration(value: f64);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineAsset+DurationMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineAsset/DurationMode")]
    enum TimelineAsset_DurationMode: i32 {
        BasedOnClips = 0i32,
        FixedLength = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineAsset+EditorSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineAsset/EditorSettings", feature = "UnityEngine+Timeline+TimelineAsset+EditorSettings")]
    class TimelineAsset_EditorSettings: __il::Il2CppObject {
        fields {
            pub m_Framerate: f64,
            pub m_ScenePreview: bool,
        }
        methods {
            ctor fn New();
            inst fn SetStandardFrameRate(enumValue: crate::UnityEngine::Timeline::StandardFrameRates);
            inst fn _ctor() = ".ctor";
            inst fn get_fps() -> f32;
            inst fn get_frameRate() -> f64;
            inst fn get_scenePreview() -> bool;
            inst fn set_fps(value: f32);
            inst fn set_frameRate(value: f64);
            inst fn set_scenePreview(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineAsset+MediaType")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineAsset/MediaType")]
    enum TimelineAsset_MediaType: i32 {
        Animation = 0i32,
        Audio = 1i32,
        Texture = 2i32,
        Script = 3i32,
        Hybrid = 4i32,
        Group = 5i32,
        ;
        Video = Texture,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineAsset+TimelineAssetUpgrade")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineAsset/TimelineAssetUpgrade", feature = "UnityEngine+Timeline+TimelineAsset+TimelineAssetUpgrade")]
    class TimelineAsset_TimelineAssetUpgrade: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineAsset+Versions")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineAsset/Versions")]
    enum TimelineAsset_Versions: i32 {
        Initial = 0i32,
    }
}
