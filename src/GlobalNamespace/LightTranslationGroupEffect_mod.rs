use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightTranslationGroupEffect")]
cordl_type! {
    #[il2cpp("", "LightTranslationGroupEffect", feature = "LightTranslationGroupEffect")]
    class LightTranslationGroupEffect: __il::Il2CppObject {
        fields {
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _handler: __il::Gc<crate::GlobalNamespace::LightTranslationEventHandler>,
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
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::LightTranslationGroupEffect_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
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
