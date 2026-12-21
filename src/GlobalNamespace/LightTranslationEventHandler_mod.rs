use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightTranslationEventHandler")]
cordl_type! {
    #[il2cpp("", "LightTranslationEventHandler", feature = "LightTranslationEventHandler")]
    class LightTranslationEventHandler: __il::Il2CppObject {
        fields {
            pub _tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _transformMask: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<crate::UnityEngine::Transform>, crate::UnityEngine::Vector3>>>,
            pub _basePositions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
            pub _xTranslationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _yTranslationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _zTranslationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _xTranslationLimits: crate::UnityEngine::Vector2,
            pub _xDistributionLimits: crate::UnityEngine::Vector2,
            pub _yTranslationLimits: crate::UnityEngine::Vector2,
            pub _yDistributionLimits: crate::UnityEngine::Vector2,
            pub _zTranslationLimits: crate::UnityEngine::Vector2,
            pub _zDistributionLimits: crate::UnityEngine::Vector2,
            pub _xMirrored: bool,
            pub _yMirrored: bool,
            pub _zMirrored: bool,
            pub _transformMode: crate::GlobalNamespace::CompositeTransformMode,
        }
        types {
            #[cfg(feature = "LightTranslationEventHandler+InitData")]
            pub InitData = crate::GlobalNamespace::LightTranslationEventHandler_InitData;
        }
        methods {
            inst fn ApplyCurrentTranslation();
            inst fn Cleanup();
            static fn ComputeTranslation(translation: f32, translationLimits: crate::UnityEngine::Vector2, distribution: f32, distributionLimits: crate::UnityEngine::Vector2, mirrored: bool) -> f32;
            inst fn HandleTranslationEvent(currentEventData: __il::Gc<crate::GlobalNamespace::LightTranslationBeatmapEventData>);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::LightTranslationEventHandler_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>);
            inst fn ProcessAxisEvent(translationTween: __il::Gc<crate::Tweening::FloatTween>, currentEventData: __il::Gc<crate::GlobalNamespace::LightTranslationBeatmapEventData>, translationLimits: crate::UnityEngine::Vector2, distributionLimits: crate::UnityEngine::Vector2, mirrored: bool);
            inst fn SetTranslation(_cordl__: f32);
            static fn SetTweenData(tween: __il::Gc<crate::Tweening::FloatTween>, from: f32, to: f32, startTime: f32, endTime: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::LightTranslationEventHandler_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LightTranslationEventHandler+InitData")]
cordl_type! {
    #[il2cpp("", "LightTranslationEventHandler/InitData", feature = "LightTranslationEventHandler+InitData")]
    class LightTranslationEventHandler_InitData: __il::Il2CppObject {
        fields {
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
            pub transformMode: crate::GlobalNamespace::CompositeTransformMode,
        }
        methods {
            ctor fn New(xMirrored: bool, yMirrored: bool, zMirrored: bool, xTransform: __il::Gc<crate::UnityEngine::Transform>, yTransform: __il::Gc<crate::UnityEngine::Transform>, zTransform: __il::Gc<crate::UnityEngine::Transform>, xTranslationLimits: crate::UnityEngine::Vector2, xDistributionLimits: crate::UnityEngine::Vector2, yTranslationLimits: crate::UnityEngine::Vector2, yDistributionLimits: crate::UnityEngine::Vector2, zTranslationLimits: crate::UnityEngine::Vector2, zDistributionLimits: crate::UnityEngine::Vector2, transformMode: crate::GlobalNamespace::CompositeTransformMode);
            inst fn _ctor(xMirrored: bool, yMirrored: bool, zMirrored: bool, xTransform: __il::Gc<crate::UnityEngine::Transform>, yTransform: __il::Gc<crate::UnityEngine::Transform>, zTransform: __il::Gc<crate::UnityEngine::Transform>, xTranslationLimits: crate::UnityEngine::Vector2, xDistributionLimits: crate::UnityEngine::Vector2, yTranslationLimits: crate::UnityEngine::Vector2, yDistributionLimits: crate::UnityEngine::Vector2, zTranslationLimits: crate::UnityEngine::Vector2, zDistributionLimits: crate::UnityEngine::Vector2, transformMode: crate::GlobalNamespace::CompositeTransformMode) = ".ctor";
        }
    }
}
