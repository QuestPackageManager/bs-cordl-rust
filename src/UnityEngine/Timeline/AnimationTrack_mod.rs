use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AnimationTrack")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AnimationTrack", feature = "UnityEngine+Timeline+AnimationTrack")]
    class AnimationTrack: crate::UnityEngine::Timeline::TrackAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::Timeline::ILayerable,
        }
        fields {
            pub m_InfiniteClipPreExtrapolation: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation,
            pub m_InfiniteClipPostExtrapolation: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation,
            pub m_InfiniteClipOffsetPosition: crate::UnityEngine::Vector3,
            pub m_InfiniteClipOffsetEulerAngles: crate::UnityEngine::Vector3,
            pub m_InfiniteClipTimeOffset: f64,
            pub m_InfiniteClipRemoveOffset: bool,
            pub m_InfiniteClipApplyFootIK: bool,
            pub mInfiniteClipLoop: crate::UnityEngine::Timeline::AnimationPlayableAsset_LoopMode,
            pub m_MatchTargetFields: crate::UnityEngine::Timeline::MatchTargetFields,
            pub m_Position: crate::UnityEngine::Vector3,
            pub m_EulerAngles: crate::UnityEngine::Vector3,
            pub m_AvatarMask: __il::Gc<crate::UnityEngine::AvatarMask>,
            pub m_ApplyAvatarMask: bool,
            pub m_TrackOffset: crate::UnityEngine::Timeline::TrackOffset,
            pub m_InfiniteClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub m_OpenClipOffsetRotation: crate::UnityEngine::Quaternion,
            pub m_Rotation: crate::UnityEngine::Quaternion,
            pub m_ApplyOffsets: bool,
        }
        consts {
            k_DefaultInfiniteClipName: &'static str = "Recorded";
            k_DefaultRecordableClipName: &'static str = "Recorded";
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+AnimationTrack+AnimationTrackUpgrade")]
            pub AnimationTrackUpgrade = crate::UnityEngine::Timeline::AnimationTrack_AnimationTrackUpgrade;
        }
        methods {
            inst fn AnimatesRootTransform() -> bool;
            inst fn ApplyTrackOffset(graph: crate::UnityEngine::Playables::PlayableGraph, root: crate::UnityEngine::Playables::Playable, go: __il::Gc<crate::UnityEngine::GameObject>, mode: crate::UnityEngine::Timeline::AppliedOffsetMode) -> crate::UnityEngine::Playables::Playable;
            inst fn AssignAnimationClip(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>, animClip: __il::Gc<crate::UnityEngine::AnimationClip>);
            inst fn AttachDefaultBlend(graph: crate::UnityEngine::Playables::PlayableGraph, mixer: crate::UnityEngine::Animations::AnimationLayerMixerPlayable, requireOffset: bool);
            inst fn AttachOffsetPlayable(graph: crate::UnityEngine::Playables::PlayableGraph, playable: crate::UnityEngine::Playables::Playable, pos: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Playables::Playable;
            virtual(31) fn CalculateItemsHash() -> i32;
            virtual(33) fn CanCompileClips() -> bool;
            inst fn CompileTrackPlayable(graph: crate::UnityEngine::Playables::PlayableGraph, track: __il::Gc<crate::UnityEngine::Timeline::AnimationTrack>, go: __il::Gc<crate::UnityEngine::GameObject>, tree: __il::Gc<crate::UnityEngine::Timeline::IntervalTree_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>, mode: crate::UnityEngine::Timeline::AppliedOffsetMode) -> crate::UnityEngine::Playables::Playable;
            inst fn CreateClip(clip: __il::Gc<crate::UnityEngine::AnimationClip>) -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            static fn CreateGroupMixer(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, inputCount: i32) -> crate::UnityEngine::Animations::AnimationLayerMixerPlayable;
            inst fn CreateInfiniteClip(infiniteClipName: __il::Gc<__il::Il2CppString>);
            inst fn CreateInfiniteTrackPlayable(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, tree: __il::Gc<crate::UnityEngine::Timeline::IntervalTree_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>, mode: crate::UnityEngine::Timeline::AppliedOffsetMode) -> crate::UnityEngine::Playables::Playable;
            virtual(26) fn CreateMixerPlayableGraph(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, tree: __il::Gc<crate::UnityEngine::Timeline::IntervalTree_1<__il::Gc<crate::UnityEngine::Timeline::RuntimeElement>>>) -> crate::UnityEngine::Playables::Playable;
            inst fn CreateRecordableClip(animClipName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Timeline::TimelineClip>;
            static fn FindInHierarchyBreadthFirst(t: __il::Gc<crate::UnityEngine::Transform>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Transform>;
            virtual(29) fn GatherProperties(director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>, driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>);
            inst fn GetAnimationClips(animClips: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::AnimationClip>>>);
            inst fn GetBinding(director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>) -> __il::Gc<crate::UnityEngine::Animator>;
            inst fn GetDefaultBlendCount() -> i32;
            virtual(27) fn GetEvaluationTime(outStart: __il::ByRefMut<f64>, outDuration: __il::ByRefMut<f64>);
            inst fn GetGenericRootNode(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn GetOffsetMode(go: __il::Gc<crate::UnityEngine::GameObject>, animatesRootTransform: bool) -> crate::UnityEngine::Timeline::AppliedOffsetMode;
            virtual(28) fn GetSequenceTime(outStart: __il::ByRefMut<f64>, outDuration: __il::ByRefMut<f64>);
            inst fn HasController(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> bool;
            inst fn IsRootTransformDisabledByMask(gameObject: __il::Gc<crate::UnityEngine::GameObject>, genericRootNode: __il::Gc<crate::UnityEngine::Transform>) -> bool;
            ctor fn New();
            virtual(30) fn OnCreateClip(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>);
            virtual(22) fn OnUpgradeFromVersion(oldVersion: i32);
            inst fn RequiresMotionXPlayable(mode: crate::UnityEngine::Timeline::AppliedOffsetMode, gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> bool;
            inst fn ResetOffsets();
            inst fn UnityEngine_Timeline_ILayerable_CreateLayerMixer(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>, inputCount: i32) -> crate::UnityEngine::Playables::Playable = "UnityEngine.Timeline.ILayerable.CreateLayerMixer";
            inst fn UpdateClipOffsets();
            static fn UsesAbsoluteMotion(mode: crate::UnityEngine::Timeline::AppliedOffsetMode) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_applyAvatarMask() -> bool;
            inst fn get_applyOffsets() -> bool;
            inst fn get_avatarMask() -> __il::Gc<crate::UnityEngine::AvatarMask>;
            inst fn get_eulerAngles() -> crate::UnityEngine::Vector3;
            inst fn get_inClipMode() -> bool;
            inst fn get_infiniteClip() -> __il::Gc<crate::UnityEngine::AnimationClip>;
            inst fn get_infiniteClipApplyFootIK() -> bool;
            inst fn get_infiniteClipLoop() -> crate::UnityEngine::Timeline::AnimationPlayableAsset_LoopMode;
            inst fn get_infiniteClipOffsetEulerAngles() -> crate::UnityEngine::Vector3;
            inst fn get_infiniteClipOffsetPosition() -> crate::UnityEngine::Vector3;
            inst fn get_infiniteClipOffsetRotation() -> crate::UnityEngine::Quaternion;
            inst fn get_infiniteClipPostExtrapolation() -> crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation;
            inst fn get_infiniteClipPreExtrapolation() -> crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation;
            inst fn get_infiniteClipRemoveOffset() -> bool;
            inst fn get_infiniteClipTimeOffset() -> f64;
            inst fn get_matchTargetFields() -> crate::UnityEngine::Timeline::MatchTargetFields;
            inst fn get_openClipOffsetEulerAngles() -> crate::UnityEngine::Vector3;
            inst fn get_openClipOffsetPosition() -> crate::UnityEngine::Vector3;
            inst fn get_openClipOffsetRotation() -> crate::UnityEngine::Quaternion;
            inst fn get_openClipPostExtrapolation() -> crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation;
            inst fn get_openClipPreExtrapolation() -> crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation;
            virtual(8) fn get_outputs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::PlayableBinding>>;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_rotation() -> crate::UnityEngine::Quaternion;
            inst fn get_trackOffset() -> crate::UnityEngine::Timeline::TrackOffset;
            inst fn set_applyAvatarMask(value: bool);
            inst fn set_applyOffsets(value: bool);
            inst fn set_avatarMask(value: __il::Gc<crate::UnityEngine::AvatarMask>);
            inst fn set_eulerAngles(value: crate::UnityEngine::Vector3);
            inst fn set_infiniteClip(value: __il::Gc<crate::UnityEngine::AnimationClip>);
            inst fn set_infiniteClipApplyFootIK(value: bool);
            inst fn set_infiniteClipLoop(value: crate::UnityEngine::Timeline::AnimationPlayableAsset_LoopMode);
            inst fn set_infiniteClipOffsetEulerAngles(value: crate::UnityEngine::Vector3);
            inst fn set_infiniteClipOffsetPosition(value: crate::UnityEngine::Vector3);
            inst fn set_infiniteClipOffsetRotation(value: crate::UnityEngine::Quaternion);
            inst fn set_infiniteClipPostExtrapolation(value: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation);
            inst fn set_infiniteClipPreExtrapolation(value: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation);
            inst fn set_infiniteClipRemoveOffset(value: bool);
            inst fn set_infiniteClipTimeOffset(value: f64);
            inst fn set_matchTargetFields(value: crate::UnityEngine::Timeline::MatchTargetFields);
            inst fn set_openClipOffsetEulerAngles(value: crate::UnityEngine::Vector3);
            inst fn set_openClipOffsetPosition(value: crate::UnityEngine::Vector3);
            inst fn set_openClipOffsetRotation(value: crate::UnityEngine::Quaternion);
            inst fn set_openClipPostExtrapolation(value: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation);
            inst fn set_openClipPreExtrapolation(value: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_rotation(value: crate::UnityEngine::Quaternion);
            inst fn set_trackOffset(value: crate::UnityEngine::Timeline::TrackOffset);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AnimationTrack+AnimationTrackUpgrade")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AnimationTrack/AnimationTrackUpgrade", feature = "UnityEngine+Timeline+AnimationTrack+AnimationTrackUpgrade")]
    class AnimationTrack_AnimationTrackUpgrade: __il::Il2CppObject {
        methods {
            static fn ConvertInfiniteTrack(track: __il::Gc<crate::UnityEngine::Timeline::AnimationTrack>);
            static fn ConvertRootMotion(track: __il::Gc<crate::UnityEngine::Timeline::AnimationTrack>);
            static fn ConvertRotationsToEuler(track: __il::Gc<crate::UnityEngine::Timeline::AnimationTrack>);
        }
    }
}
