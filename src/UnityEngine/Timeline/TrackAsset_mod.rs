use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TrackAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TrackAsset", feature = "UnityEngine+Timeline+TrackAsset")]
    class TrackAsset: crate::UnityEngine::Playables::PlayableAsset, contract = TrackAsset_Methods, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
            crate::UnityEngine::Timeline::ICurvesOwner,
            crate::UnityEngine::Timeline::IPropertyPreview,
        }
        fields {
            pub m_Version: i32,
            pub m_AnimClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub m_Locked: bool,
            pub m_Muted: bool,
            pub m_CustomPlayableFullTypename: __il::Gc<__il::Il2CppString>,
            pub m_Curves: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub m_Parent: __il::Gc<crate::UnityEngine::Playables::PlayableAsset>,
            pub m_Children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ScriptableObject>>>,
            pub m_ItemsHash: i32,
            pub m_ClipsCache: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>>>,
            pub m_Start: crate::UnityEngine::Timeline::DiscreteTime,
            pub m_End: crate::UnityEngine::Timeline::DiscreteTime,
            pub m_CacheSorted: bool,
            pub m_BlendsValid: bool,
            pub m_SupportsNotifications: crate::System::Nullable_1<bool>,
            pub m_ChildTrackCache: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>,
            pub m_Clips: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>>>,
            pub m_Markers: crate::UnityEngine::Timeline::MarkerList,
        }
        consts {
            kDefaultCurvesName: &'static str = "Track Parameters";
            k_LatestVersion: i32 = 3i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+TrackAsset+TrackAssetUpgrade")]
            pub TrackAssetUpgrade = crate::UnityEngine::Timeline::TrackAsset_TrackAssetUpgrade;
            #[cfg(feature = "UnityEngine+Timeline+TrackAsset+TransientBuildData")]
            pub TransientBuildData = crate::UnityEngine::Timeline::TrackAsset_TransientBuildData;
            #[cfg(feature = "UnityEngine+Timeline+TrackAsset+Versions")]
            pub Versions = crate::UnityEngine::Timeline::TrackAsset_Versions;
        }
        methods {
            inst fn AddChild(child: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            inst fn AddClip(newClip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>);
            inst fn AddMarker(e: __il::Gc<crate::UnityEngine::ScriptableObject>);
            virtual(31) fn CalculateItemsHash() -> i32;
            virtual(33) fn CanCompileClips() -> bool;
            inst fn CanCompileNotifications() -> bool;
            inst fn CanCreateMixerRecursive() -> bool;
            virtual(34) fn CanCreateTrackMixer() -> bool;
            inst fn ClearClipsInternal();
            inst fn ClearMarkers();
            inst fn ClearSubTracksInternal();
            virtual(25) fn CompileClips(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, timelineClips: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>>>, tree: __il::Gc<crate::UnityEngine::Timeline::IntervalTree_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>) -> crate::UnityEngine::Playables::Playable;
            inst fn ConfigureTrackAnimation(tree: __il::Gc<crate::UnityEngine::Timeline::IntervalTree_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>, go: __il::Gc<crate::UnityEngine::GameObject>, blend: crate::UnityEngine::Playables::Playable);
            inst fn CreateAndAddNewClipOfType(requestedType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            inst fn CreateClipFromAsset(playableAsset: __il::Gc<crate::UnityEngine::ScriptableObject>) -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            inst fn CreateClipFromPlayableAsset(asset: __il::Gc<crate::UnityEngine::Playables::IPlayableAsset>) -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            inst fn CreateClipOfType(requestedType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            inst fn CreateClip_0<T>() -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip> = "CreateClip";
            inst fn CreateClip_Type1(requestedType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip> = "CreateClip";
            inst fn CreateCurves(curvesClipName: __il::Gc<__il::Il2CppString>);
            inst fn CreateDefaultClip() -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            inst fn CreateMarker_Type_f64_0(_cordl_type: __il::Gc<crate::System::Type>, _cordl_time: f64) -> __il::Gc<crate::UnityEngine::Timeline::IMarker> = "CreateMarker";
            inst fn CreateMarker_f64_1<T>(_cordl_time: f64) -> T = "CreateMarker";
            virtual(26) fn CreateMixerPlayableGraph(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, tree: __il::Gc<crate::UnityEngine::Timeline::IntervalTree_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>) -> crate::UnityEngine::Playables::Playable;
            inst fn CreateNewClipContainerInternal() -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            inst fn CreateNotificationsPlayable(graph: crate::UnityEngine::Playables::PlayableGraph, mixerPlayable: crate::UnityEngine::Playables::Playable, go: __il::Gc<crate::UnityEngine::GameObject>, timelinePlayable: crate::UnityEngine::Playables::Playable) -> crate::UnityEngine::Playables::Playable;
            inst fn CreatePlayableGraph(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, tree: __il::Gc<crate::UnityEngine::Timeline::IntervalTree_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>, timelinePlayable: crate::UnityEngine::Playables::Playable) -> crate::UnityEngine::Playables::Playable;
            inst fn CreatePlayable_PlayableGraph_GameObject0(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable = "CreatePlayable";
            virtual(32) fn CreatePlayable_TimelineClip1(graph: crate::UnityEngine::Playables::PlayableGraph, gameObject: __il::Gc<crate::UnityEngine::GameObject>, clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>) -> crate::UnityEngine::Playables::Playable = "CreatePlayable";
            virtual(24) fn CreateTrackMixer(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, inputCount: i32) -> crate::UnityEngine::Playables::Playable;
            inst fn DeleteClip(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>) -> bool;
            inst fn DeleteMarker(marker: __il::Gc<crate::UnityEngine::Timeline::IMarker>) -> bool;
            inst fn DeleteMarkerRaw(marker: __il::Gc<crate::UnityEngine::ScriptableObject>) -> bool;
            inst fn GatherCompilableTracks(tracks: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>);
            inst fn GatherNotifications(markers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::IMarker>>>);
            virtual(29) fn GatherProperties(director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>, driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>);
            static fn GetAnimationClipHash(clip: __il::Gc<crate::UnityEngine::AnimationClip>) -> i32;
            inst fn GetChildTracks() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>;
            inst fn GetClips() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>>>;
            inst fn GetClipsHash() -> i32;
            virtual(27) fn GetEvaluationTime(outStart: __il::ByRefMut<f64>, outDuration: __il::ByRefMut<f64>);
            inst fn GetGameObjectBinding(director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn GetMarker(idx: i32) -> __il::Gc<crate::UnityEngine::Timeline::IMarker>;
            inst fn GetMarkerCount() -> i32;
            inst fn GetMarkers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::IMarker>>>;
            inst fn GetMarkersRaw() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ScriptableObject>>>;
            inst fn GetNotificationDuration() -> f64;
            virtual(28) fn GetSequenceTime(outStart: __il::ByRefMut<f64>, outDuration: __il::ByRefMut<f64>);
            inst fn GetTimeRangeHash() -> i32;
            inst fn HasNotifications() -> bool;
            virtual(35) fn Hash() -> i32;
            inst fn Invalidate();
            inst fn IsCompilable() -> bool;
            inst fn MoveLastTrackBefore(asset: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            ctor fn New();
            virtual(21) fn OnAfterTrackDeserialize();
            virtual(20) fn OnBeforeTrackSerialize();
            inst fn OnClipMove(clip: __il::Gc<crate::UnityEngine::Timeline::ITimelineClipAsset>);
            virtual(30) fn OnCreateClip(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>);
            virtual(22) fn OnUpgradeFromVersion(oldVersion: i32);
            inst fn RemoveClip(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>);
            inst fn RemoveSubTrack(child: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>) -> bool;
            inst fn SortClips();
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn UnityEngine_Timeline_ICurvesOwner_get_asset() -> __il::Gc<crate::UnityEngine::Object> = "UnityEngine.Timeline.ICurvesOwner.get_asset";
            inst fn UnityEngine_Timeline_ICurvesOwner_get_assetOwner() -> __il::Gc<crate::UnityEngine::Object> = "UnityEngine.Timeline.ICurvesOwner.get_assetOwner";
            inst fn UnityEngine_Timeline_ICurvesOwner_get_defaultCurvesName() -> __il::Gc<__il::Il2CppString> = "UnityEngine.Timeline.ICurvesOwner.get_defaultCurvesName";
            inst fn UnityEngine_Timeline_ICurvesOwner_get_targetTrack() -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset> = "UnityEngine.Timeline.ICurvesOwner.get_targetTrack";
            inst fn UpdateChildTrackCache();
            inst fn UpdateDuration();
            inst fn UpgradeToLatestVersion();
            inst fn ValidateClipType(clipType: __il::Gc<crate::System::Type>) -> bool;
            inst fn __internalAwake();
            inst fn _ctor() = ".ctor";
            static fn add_OnClipPlayableCreate(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>, __il::Gc<crate::UnityEngine::GameObject>, crate::UnityEngine::Playables::Playable>>);
            static fn add_OnTrackAnimationPlayableCreate(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>, __il::Gc<crate::UnityEngine::GameObject>, crate::UnityEngine::Playables::Playable>>);
            inst fn get_blendsValid() -> bool;
            inst fn get_clips() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>>>;
            inst fn get_curves() -> __il::Gc<crate::UnityEngine::AnimationClip>;
            inst fn get_customPlayableTypename() -> __il::Gc<__il::Il2CppString>;
            inst fn get_duration() -> f64;
            inst fn get_end() -> f64;
            inst fn get_hasClips() -> bool;
            inst fn get_hasCurves() -> bool;
            virtual(23) fn get_isEmpty() -> bool;
            inst fn get_isSubTrack() -> bool;
            inst fn get_locked() -> bool;
            inst fn get_lockedInHierarchy() -> bool;
            inst fn get_muted() -> bool;
            inst fn get_mutedInHierarchy() -> bool;
            virtual(8) fn get_outputs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::PlayableBinding>>;
            inst fn get_parent() -> __il::Gc<crate::UnityEngine::Playables::PlayableAsset>;
            inst fn get_start() -> f64;
            inst fn get_subTracksObjects() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ScriptableObject>>>;
            inst fn get_supportsNotifications() -> bool;
            inst fn get_timelineAsset() -> __il::Gc<crate::UnityEngine::Timeline::TimelineAsset>;
            static fn remove_OnClipPlayableCreate(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>, __il::Gc<crate::UnityEngine::GameObject>, crate::UnityEngine::Playables::Playable>>);
            static fn remove_OnTrackAnimationPlayableCreate(value: __il::Gc<crate::System::Action_3<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>, __il::Gc<crate::UnityEngine::GameObject>, crate::UnityEngine::Playables::Playable>>);
            inst fn set_blendsValid(value: bool);
            inst fn set_curves(value: __il::Gc<crate::UnityEngine::AnimationClip>);
            inst fn set_customPlayableTypename(value: __il::Gc<__il::Il2CppString>);
            inst fn set_locked(value: bool);
            inst fn set_muted(value: bool);
            inst fn set_parent(value: __il::Gc<crate::UnityEngine::Playables::PlayableAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TrackAsset+TrackAssetUpgrade")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TrackAsset/TrackAssetUpgrade", feature = "UnityEngine+Timeline+TrackAsset+TrackAssetUpgrade")]
    class TrackAsset_TrackAssetUpgrade: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TrackAsset+TransientBuildData")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TrackAsset/TransientBuildData", feature = "UnityEngine+Timeline+TrackAsset+TransientBuildData")]
    struct TrackAsset_TransientBuildData {
        fields {
            pub trackList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>,
            pub clipList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::TimelineClip>>>,
            pub markerList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::IMarker>>>,
        }
        methods {
            inst fn Clear();
            static fn Create() -> crate::UnityEngine::Timeline::TrackAsset_TransientBuildData;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TrackAsset+Versions")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TrackAsset/Versions")]
    enum TrackAsset_Versions: i32 {
        AnimatedTrackProperties = 3i32,
        Initial = 0i32,
        RootMotionUpgrade = 2i32,
        RotationAsEuler = 1i32,
    }
}
