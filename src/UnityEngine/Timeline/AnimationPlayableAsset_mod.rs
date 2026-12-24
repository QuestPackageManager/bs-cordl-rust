use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AnimationPlayableAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AnimationPlayableAsset", feature = "UnityEngine+Timeline+AnimationPlayableAsset")]
    class AnimationPlayableAsset: crate::UnityEngine::Playables::PlayableAsset, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
            crate::UnityEngine::Timeline::IPropertyPreview,
            crate::UnityEngine::Timeline::ITimelineClipAsset,
        }
        fields {
            pub m_Clip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub m_Position: crate::UnityEngine::Vector3,
            pub m_EulerAngles: crate::UnityEngine::Vector3,
            pub m_UseTrackMatchFields: bool,
            pub m_MatchTargetFields: crate::UnityEngine::Timeline::MatchTargetFields,
            pub m_RemoveStartOffset: bool,
            pub m_ApplyFootIK: bool,
            pub m_Loop: crate::UnityEngine::Timeline::AnimationPlayableAsset_LoopMode,
            pub _appliedOffsetMode_k__BackingField: crate::UnityEngine::Timeline::AppliedOffsetMode,
            pub m_Version: i32,
            pub m_Rotation: crate::UnityEngine::Quaternion,
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+AnimationPlayableAsset+AnimationPlayableAssetUpgrade")]
            pub AnimationPlayableAssetUpgrade = crate::UnityEngine::Timeline::AnimationPlayableAsset_AnimationPlayableAssetUpgrade;
            #[cfg(feature = "UnityEngine+Timeline+AnimationPlayableAsset+LoopMode")]
            pub LoopMode = crate::UnityEngine::Timeline::AnimationPlayableAsset_LoopMode;
            #[cfg(feature = "UnityEngine+Timeline+AnimationPlayableAsset+Versions")]
            pub Versions = crate::UnityEngine::Timeline::AnimationPlayableAsset_Versions;
        }
        methods {
            static fn CreatePlayable_AnimationClip_Vector3_Vector3__cordl_bool_AppliedOffsetMode__cordl_bool_AnimationPlayableAsset_LoopMode1(graph: crate::UnityEngine::Playables::PlayableGraph, clip: __il::Gc<crate::UnityEngine::AnimationClip>, positionOffset: crate::UnityEngine::Vector3, eulerOffset: crate::UnityEngine::Vector3, removeStartOffset: bool, mode: crate::UnityEngine::Timeline::AppliedOffsetMode, applyFootIK: bool, _cordl_loop: crate::UnityEngine::Timeline::AnimationPlayableAsset_LoopMode) -> crate::UnityEngine::Playables::Playable = "CreatePlayable";
            virtual(6) fn CreatePlayable_GameObject0(graph: crate::UnityEngine::Playables::PlayableGraph, go: __il::Gc<crate::UnityEngine::GameObject>) -> crate::UnityEngine::Playables::Playable = "CreatePlayable";
            inst fn GatherProperties(director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>, driver: __il::Gc<crate::UnityEngine::Timeline::IPropertyCollector>);
            static fn HasRootTransforms(clip: __il::Gc<crate::UnityEngine::AnimationClip>) -> bool;
            ctor fn New();
            inst fn OnUpgradeFromVersion(oldVersion: i32);
            inst fn ResetOffsets();
            static fn ShouldApplyOffset(mode: crate::UnityEngine::Timeline::AppliedOffsetMode, clip: __il::Gc<crate::UnityEngine::AnimationClip>) -> bool;
            static fn ShouldApplyScaleRemove(mode: crate::UnityEngine::Timeline::AppliedOffsetMode) -> bool;
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn _ctor() = ".ctor";
            inst fn get_appliedOffsetMode() -> crate::UnityEngine::Timeline::AppliedOffsetMode;
            inst fn get_applyFootIK() -> bool;
            inst fn get_clip() -> __il::Gc<crate::UnityEngine::AnimationClip>;
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
            virtual(7) fn get_duration() -> f64;
            inst fn get_eulerAngles() -> crate::UnityEngine::Vector3;
            inst fn get_hasRootTransforms() -> bool;
            inst fn get_loop() -> crate::UnityEngine::Timeline::AnimationPlayableAsset_LoopMode;
            inst fn get_matchTargetFields() -> crate::UnityEngine::Timeline::MatchTargetFields;
            virtual(8) fn get_outputs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::PlayableBinding>>;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_removeStartOffset() -> bool;
            inst fn get_rotation() -> crate::UnityEngine::Quaternion;
            inst fn get_useTrackMatchFields() -> bool;
            inst fn set_appliedOffsetMode(value: crate::UnityEngine::Timeline::AppliedOffsetMode);
            inst fn set_applyFootIK(value: bool);
            inst fn set_clip(value: __il::Gc<crate::UnityEngine::AnimationClip>);
            inst fn set_eulerAngles(value: crate::UnityEngine::Vector3);
            inst fn set_loop(value: crate::UnityEngine::Timeline::AnimationPlayableAsset_LoopMode);
            inst fn set_matchTargetFields(value: crate::UnityEngine::Timeline::MatchTargetFields);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_removeStartOffset(value: bool);
            inst fn set_rotation(value: crate::UnityEngine::Quaternion);
            inst fn set_useTrackMatchFields(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Timeline+AnimationPlayableAsset+AnimationPlayableAssetUpgrade"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AnimationPlayableAsset/AnimationPlayableAssetUpgrade", feature = "UnityEngine+Timeline+AnimationPlayableAsset+AnimationPlayableAssetUpgrade")]
    class AnimationPlayableAsset_AnimationPlayableAssetUpgrade: __il::Il2CppObject {
        methods {
            static fn ConvertRotationToEuler(asset: __il::Gc<crate::UnityEngine::Timeline::AnimationPlayableAsset>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AnimationPlayableAsset+LoopMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AnimationPlayableAsset/LoopMode")]
    enum AnimationPlayableAsset_LoopMode: i32 {
        Off = 2i32,
        On = 1i32,
        UseSourceAsset = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+AnimationPlayableAsset+Versions")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "AnimationPlayableAsset/Versions")]
    enum AnimationPlayableAsset_Versions: i32 {
        Initial = 0i32,
        RotationAsEuler = 1i32,
    }
}
