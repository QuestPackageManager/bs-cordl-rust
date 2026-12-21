use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineClip")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineClip", feature = "UnityEngine+Timeline+TimelineClip")]
    class TimelineClip: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
            crate::UnityEngine::Timeline::ICurvesOwner,
        }
        fields {
            pub m_Version: i32,
            pub m_Start: f64,
            pub m_ClipIn: f64,
            pub m_Asset: __il::Gc<crate::UnityEngine::Object>,
            pub m_Duration: f64,
            pub m_TimeScale: f64,
            pub m_ParentTrack: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>,
            pub m_EaseInDuration: f64,
            pub m_EaseOutDuration: f64,
            pub m_BlendInDuration: f64,
            pub m_BlendOutDuration: f64,
            pub m_MixInCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub m_MixOutCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub m_BlendInCurveMode: crate::UnityEngine::Timeline::TimelineClip_BlendCurveMode,
            pub m_BlendOutCurveMode: crate::UnityEngine::Timeline::TimelineClip_BlendCurveMode,
            pub m_ExposedParameterNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_AnimationCurves: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub m_Recordable: bool,
            pub m_PostExtrapolationMode: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation,
            pub m_PreExtrapolationMode: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation,
            pub m_PostExtrapolationTime: f64,
            pub m_PreExtrapolationTime: f64,
            pub m_DisplayName: __il::Gc<__il::Il2CppString>,
        }
        consts {
            k_LatestVersion: i32 = 1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+TimelineClip+BlendCurveMode")]
            pub BlendCurveMode = crate::UnityEngine::Timeline::TimelineClip_BlendCurveMode;
            #[cfg(feature = "UnityEngine+Timeline+TimelineClip+ClipExtrapolation")]
            pub ClipExtrapolation = crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation;
            #[cfg(feature = "UnityEngine+Timeline+TimelineClip+TimelineClipUpgrade")]
            pub TimelineClipUpgrade = crate::UnityEngine::Timeline::TimelineClip_TimelineClipUpgrade;
            #[cfg(feature = "UnityEngine+Timeline+TimelineClip+Versions")]
            pub Versions = crate::UnityEngine::Timeline::TimelineClip_Versions;
        }
        methods {
            static fn CalculateEasingRatio(easeIn: f64, easeOut: f64) -> f64;
            inst fn ConformEaseValues();
            inst fn CreateCurves(curvesClipName: __il::Gc<__il::Il2CppString>);
            inst fn EvaluateMixIn(_cordl_time: f64) -> f32;
            inst fn EvaluateMixOut(_cordl_time: f64) -> f32;
            inst fn FromLocalTimeUnbound(_cordl_time: f64) -> f64;
            static fn GetDefaultMixInCurve() -> __il::Gc<crate::UnityEngine::AnimationCurve>;
            static fn GetDefaultMixOutCurve() -> __il::Gc<crate::UnityEngine::AnimationCurve>;
            static fn GetExtrapolatedTime(_cordl_time: f64, mode: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation, duration: f64) -> f64;
            inst fn GetParentTrack() -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset>;
            inst fn Hash() -> i32;
            inst fn IsExtrapolatedTime(sequenceTime: f64) -> bool;
            inst fn IsPostExtrapolatedTime(sequenceTime: f64) -> bool;
            inst fn IsPreExtrapolatedTime(sequenceTime: f64) -> bool;
            ctor fn New(parent: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            static fn SanitizeTimeValue(value: f64, defaultValue: f64) -> f64;
            inst fn SetParentTrack_Internal(newParentTrack: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            inst fn SetPostExtrapolationTime(_cordl_time: f64);
            inst fn SetPreExtrapolationTime(_cordl_time: f64);
            inst fn ToLocalTime(_cordl_time: f64) -> f64;
            inst fn ToLocalTimeUnbound(_cordl_time: f64) -> f64;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn UnityEngine_Timeline_ICurvesOwner_get_assetOwner() -> __il::Gc<crate::UnityEngine::Object> = "UnityEngine.Timeline.ICurvesOwner.get_assetOwner";
            inst fn UnityEngine_Timeline_ICurvesOwner_get_defaultCurvesName() -> __il::Gc<__il::Il2CppString> = "UnityEngine.Timeline.ICurvesOwner.get_defaultCurvesName";
            inst fn UnityEngine_Timeline_ICurvesOwner_get_targetTrack() -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset> = "UnityEngine.Timeline.ICurvesOwner.get_targetTrack";
            inst fn UpdateDirty(oldValue: f64, newValue: f64);
            inst fn UpgradeToLatestVersion();
            inst fn _ctor(parent: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>) = ".ctor";
            inst fn get_animationClip() -> __il::Gc<crate::UnityEngine::AnimationClip>;
            inst fn get_asset() -> __il::Gc<crate::UnityEngine::Object>;
            inst fn get_blendInCurveMode() -> crate::UnityEngine::Timeline::TimelineClip_BlendCurveMode;
            inst fn get_blendInDuration() -> f64;
            inst fn get_blendOutCurveMode() -> crate::UnityEngine::Timeline::TimelineClip_BlendCurveMode;
            inst fn get_blendOutDuration() -> f64;
            inst fn get_clipAssetDuration() -> f64;
            inst fn get_clipCaps() -> crate::UnityEngine::Timeline::ClipCaps;
            inst fn get_clipIn() -> f64;
            inst fn get_curves() -> __il::Gc<crate::UnityEngine::AnimationClip>;
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_duration() -> f64;
            inst fn get_easeInDuration() -> f64;
            inst fn get_easeOutDuration() -> f64;
            inst fn get_easeOutTime() -> f64;
            inst fn get_eastOutTime() -> f64;
            inst fn get_end() -> f64;
            inst fn get_exposedParameters() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_extrapolatedDuration() -> f64;
            inst fn get_extrapolatedStart() -> f64;
            inst fn get_hasBlendIn() -> bool;
            inst fn get_hasBlendOut() -> bool;
            inst fn get_hasCurves() -> bool;
            inst fn get_hasPostExtrapolation() -> bool;
            inst fn get_hasPreExtrapolation() -> bool;
            inst fn get_mixInCurve() -> __il::Gc<crate::UnityEngine::AnimationCurve>;
            inst fn get_mixInDuration() -> f64;
            inst fn get_mixInPercentage() -> f32;
            inst fn get_mixOutCurve() -> __il::Gc<crate::UnityEngine::AnimationCurve>;
            inst fn get_mixOutDuration() -> f64;
            inst fn get_mixOutPercentage() -> f32;
            inst fn get_mixOutTime() -> f64;
            inst fn get_parentTrack() -> __il::Gc<crate::UnityEngine::Timeline::TrackAsset>;
            inst fn get_postExtrapolationMode() -> crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation;
            inst fn get_preExtrapolationMode() -> crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation;
            inst fn get_recordable() -> bool;
            inst fn get_start() -> f64;
            inst fn get_timeScale() -> f64;
            inst fn get_underlyingAsset() -> __il::Gc<crate::UnityEngine::Object>;
            inst fn set_asset(value: __il::Gc<crate::UnityEngine::Object>);
            inst fn set_blendInCurveMode(value: crate::UnityEngine::Timeline::TimelineClip_BlendCurveMode);
            inst fn set_blendInDuration(value: f64);
            inst fn set_blendOutCurveMode(value: crate::UnityEngine::Timeline::TimelineClip_BlendCurveMode);
            inst fn set_blendOutDuration(value: f64);
            inst fn set_clipIn(value: f64);
            inst fn set_curves(value: __il::Gc<crate::UnityEngine::AnimationClip>);
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_duration(value: f64);
            inst fn set_easeInDuration(value: f64);
            inst fn set_easeOutDuration(value: f64);
            inst fn set_mixInCurve(value: __il::Gc<crate::UnityEngine::AnimationCurve>);
            inst fn set_mixOutCurve(value: __il::Gc<crate::UnityEngine::AnimationCurve>);
            inst fn set_parentTrack(value: __il::Gc<crate::UnityEngine::Timeline::TrackAsset>);
            inst fn set_postExtrapolationMode(value: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation);
            inst fn set_preExtrapolationMode(value: crate::UnityEngine::Timeline::TimelineClip_ClipExtrapolation);
            inst fn set_recordable(value: bool);
            inst fn set_start(value: f64);
            inst fn set_timeScale(value: f64);
            inst fn set_underlyingAsset(value: __il::Gc<crate::UnityEngine::Object>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineClip+BlendCurveMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineClip/BlendCurveMode")]
    enum TimelineClip_BlendCurveMode: i32 {
        Auto = 0i32,
        Manual = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineClip+ClipExtrapolation")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineClip/ClipExtrapolation")]
    enum TimelineClip_ClipExtrapolation: i32 {
        Continue = 4i32,
        Hold = 1i32,
        Loop = 2i32,
        None = 0i32,
        PingPong = 3i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineClip+TimelineClipUpgrade")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineClip/TimelineClipUpgrade", feature = "UnityEngine+Timeline+TimelineClip+TimelineClipUpgrade")]
    class TimelineClip_TimelineClipUpgrade: __il::Il2CppObject {
        methods {
            static fn UpgradeClipInFromGlobalToLocal(clip: __il::Gc<crate::UnityEngine::Timeline::TimelineClip>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineClip+Versions")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineClip/Versions")]
    enum TimelineClip_Versions: i32 {
        ClipInFromGlobalToLocal = 1i32,
        Initial = 0i32,
    }
}
