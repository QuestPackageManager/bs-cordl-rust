use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightTranslationGroupEffect")]
cordl_type! {
    #[il2cpp("", "LightTranslationGroupEffect", feature = "LightTranslationGroupEffect")]
    class LightTranslationGroupEffect: __il::Il2CppObject {
        fields {
            pub _tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _transformMask: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<crate::UnityEngine::Transform>, crate::UnityEngine::Vector3>>>,
            pub _xTranslationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _yTranslationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _zTranslationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _lightTranslationXBeatmapEventCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _lightTranslationYBeatmapEventCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
            pub _lightTranslationZBeatmapEventCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        types {
            #[cfg(feature = "LightTranslationGroupEffect+InitData")]
            pub InitData = crate::GlobalNamespace::LightTranslationGroupEffect_InitData;
        }
        methods {
            inst fn Cleanup();
            static fn ComputeTranslation(translation: f32, translationLimits: crate::UnityEngine::Vector2, distribution: f32, distributionLimits: crate::UnityEngine::Vector2, mirrored: bool) -> f32;
            inst fn GetTranslationEventHandler(translationTween: __il::Gc<crate::Tweening::FloatTween>, translationLimits: crate::UnityEngine::Vector2, distributionLimits: crate::UnityEngine::Vector2, mirrored: bool) -> __il::Gc<crate::GlobalNamespace::BeatmapDataCallback_1<__il::Gc<crate::GlobalNamespace::LightTranslationBeatmapEventData>>>;
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::LightTranslationGroupEffect_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn SetTranslation(_cordl__: f32);
            static fn SetTweenData(tween: __il::Gc<crate::Tweening::FloatTween>, from: f32, to: f32, startTime: f32, endTime: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::LightTranslationGroupEffect_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LightTranslationGroupEffect+InitData")]
cordl_type! {
    #[il2cpp("", "LightTranslationGroupEffect/InitData", feature = "LightTranslationGroupEffect+InitData")]
    class LightTranslationGroupEffect_InitData: __il::Il2CppObject {
        fields {
            pub groupId: i32,
            pub elementId: i32,
            pub xMirrored: bool,
            pub yMirrored: bool,
            pub zMirrored: bool,
            pub xTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub yTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub zTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub xTranslationLimits: crate::UnityEngine::Vector2,
            pub xDistributionLimits: crate::UnityEngine::Vector2,
            pub yTranslationLimits: crate::UnityEngine::Vector2,
            pub yDistributionLimits: crate::UnityEngine::Vector2,
            pub zTranslationLimits: crate::UnityEngine::Vector2,
            pub zDistributionLimits: crate::UnityEngine::Vector2,
        }
        methods {
            ctor fn New(groupId: i32, elementId: i32, xMirrored: bool, yMirrored: bool, zMirrored: bool, xTransform: __il::Gc<crate::UnityEngine::Transform>, yTransform: __il::Gc<crate::UnityEngine::Transform>, zTransform: __il::Gc<crate::UnityEngine::Transform>, xTranslationLimits: crate::UnityEngine::Vector2, xDistributionLimits: crate::UnityEngine::Vector2, yTranslationLimits: crate::UnityEngine::Vector2, yDistributionLimits: crate::UnityEngine::Vector2, zTranslationLimits: crate::UnityEngine::Vector2, zDistributionLimits: crate::UnityEngine::Vector2);
            inst fn _ctor(groupId: i32, elementId: i32, xMirrored: bool, yMirrored: bool, zMirrored: bool, xTransform: __il::Gc<crate::UnityEngine::Transform>, yTransform: __il::Gc<crate::UnityEngine::Transform>, zTransform: __il::Gc<crate::UnityEngine::Transform>, xTranslationLimits: crate::UnityEngine::Vector2, xDistributionLimits: crate::UnityEngine::Vector2, yTranslationLimits: crate::UnityEngine::Vector2, yDistributionLimits: crate::UnityEngine::Vector2, zTranslationLimits: crate::UnityEngine::Vector2, zDistributionLimits: crate::UnityEngine::Vector2) = ".ctor";
        }
    }
}
