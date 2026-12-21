use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelinePlayable")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelinePlayable", feature = "UnityEngine+Timeline+TimelinePlayable")]
    class TimelinePlayable: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub m_IntervalTree: __il::Gc<crate::UnityEngine::Timeline::IntervalTree_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>,
            pub m_ActiveClips: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>,
            pub m_CurrentListOfActiveClips: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>,
            pub m_ActiveBit: i32,
            pub m_PlayableCache: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>, crate::UnityEngine::Playables::Playable>>,
            pub m_EvaluateCallbacks: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Timeline::AnimationTrack>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::ITimelineEvaluateCallback>>>>>,
            pub m_AlwaysEvaluateCallbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::ITimelineEvaluateCallback>>>,
            pub m_ForceEvaluateNextEvaluate: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::Timeline::ITimelineEvaluateCallback>>>,
            pub m_InvokedThisFrame: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::Timeline::ITimelineEvaluateCallback>>>,
            pub m_ActiveTracksToEvaluateCache: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::Timeline::AnimationTrack>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+TimelinePlayable+TrackCacheManager")]
            pub TrackCacheManager = crate::UnityEngine::Timeline::TimelinePlayable_TrackCacheManager;
        }
        methods {
            inst fn AddEvaluateCallback(track: __il::Gc<crate::UnityEngine::Timeline::AnimationTrack>, callback: __il::Gc<crate::UnityEngine::Timeline::ITimelineEvaluateCallback>);
            inst fn AddOutputWeightProcessor(track: __il::Gc<crate::UnityEngine::Timeline::AnimationTrack>, animOutput: crate::UnityEngine::Animations::AnimationPlayableOutput);
            inst fn AddPlayableOutputCallbacks(track: __il::Gc<crate::UnityEngine::Timeline::AnimationTrack>, playableOutput: crate::UnityEngine::Playables::PlayableOutput);
            inst fn CacheTrack(track: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, playable: crate::UnityEngine::Playables::Playable);
            inst fn Compile(graph: crate::UnityEngine::Playables::PlayableGraph, timelinePlayable: crate::UnityEngine::Playables::Playable, tracks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>, go: __il::Gc<crate::UnityEngine::GameObject>, autoRebalance: bool, createOutputs: bool);
            inst fn CompileTrackList(graph: crate::UnityEngine::Playables::PlayableGraph, timelinePlayable: crate::UnityEngine::Playables::Playable, tracks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>, go: __il::Gc<crate::UnityEngine::GameObject>, createOutputs: bool);
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, tracks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::TrackAsset>>>, go: __il::Gc<crate::UnityEngine::GameObject>, autoRebalance: bool, createOutputs: bool) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::TimelinePlayable>>;
            inst fn CreateTrackOutput(graph: crate::UnityEngine::Playables::PlayableGraph, track: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, go: __il::Gc<crate::UnityEngine::GameObject>, playable: crate::UnityEngine::Playables::Playable, port: i32);
            inst fn CreateTrackPlayable(graph: crate::UnityEngine::Playables::PlayableGraph, timelinePlayable: crate::UnityEngine::Playables::Playable, track: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>, go: __il::Gc<crate::UnityEngine::GameObject>, createOutputs: bool) -> crate::UnityEngine::Playables::Playable;
            inst fn Evaluate(playable: crate::UnityEngine::Playables::Playable, frameData: crate::UnityEngine::Playables::FrameData);
            static fn ForAOTCompilationOnly();
            inst fn InvokeOutputCallbacks(activeRuntimeElements: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>);
            ctor fn New();
            virtual(19) fn PrepareFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            inst fn TryGetCallbackList(track: __il::Gc<crate::UnityEngine::Timeline::AnimationTrack>, list: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::ITimelineEvaluateCallback>>>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelinePlayable+TrackCacheManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelinePlayable/TrackCacheManager", feature = "UnityEngine+Timeline+TimelinePlayable+TrackCacheManager")]
    struct TimelinePlayable_TrackCacheManager {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub trackCache: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::Timeline::AnimationTrack>>>,
        }
        methods {
            inst fn Dispose();
            inst fn GetTrackAssetsFromRuntimeElements(activeRuntimeElements: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>);
            inst fn _ctor(cache: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::Timeline::AnimationTrack>>>, activeRuntimeElements: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>) = ".ctor";
        }
    }
}
