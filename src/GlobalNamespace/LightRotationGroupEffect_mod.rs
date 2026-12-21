use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightRotationGroupEffect")]
cordl_type! {
    #[il2cpp("", "LightRotationGroupEffect", feature = "LightRotationGroupEffect")]
    class LightRotationGroupEffect: __il::Il2CppObject {
        fields {
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _axis: crate::GlobalNamespace::LightAxis,
            pub _mirrored: bool,
            pub _tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _rotationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _lightRotationBeatmapEventCallbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>,
        }
        types {
            #[cfg(feature = "LightRotationGroupEffect+InitData")]
            pub InitData = crate::GlobalNamespace::LightRotationGroupEffect_InitData;
        }
        methods {
            inst fn Cleanup();
            static fn ComputeTargetAngle(startAngle: f32, targetAngle: f32, loopCount: i32, rotationOrientation: crate::GlobalNamespace::LightRotationDirection) -> f32;
            inst fn HandleRotationChangeBeatmapEvent(currentEventData: __il::Gc<crate::GlobalNamespace::LightRotationBeatmapEventData>);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::LightRotationGroupEffect_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>);
            inst fn SetRotation(rotation: f32);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::LightRotationGroupEffect_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>, beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LightRotationGroupEffect+InitData")]
cordl_type! {
    #[il2cpp("", "LightRotationGroupEffect/InitData", feature = "LightRotationGroupEffect+InitData")]
    class LightRotationGroupEffect_InitData: __il::Il2CppObject {
        fields {
            pub groupId: i32,
            pub elementId: i32,
            pub axis: crate::GlobalNamespace::LightAxis,
            pub mirrored: bool,
            pub transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            ctor fn New(groupId: i32, elementId: i32, axis: crate::GlobalNamespace::LightAxis, mirrored: bool, transform: __il::Gc<crate::UnityEngine::Transform>);
            inst fn _ctor(groupId: i32, elementId: i32, axis: crate::GlobalNamespace::LightAxis, mirrored: bool, transform: __il::Gc<crate::UnityEngine::Transform>) = ".ctor";
        }
    }
}
