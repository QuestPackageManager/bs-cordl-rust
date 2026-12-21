use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightRotationEventHandler")]
cordl_type! {
    #[il2cpp("", "LightRotationEventHandler", feature = "LightRotationEventHandler")]
    class LightRotationEventHandler: __il::Il2CppObject {
        fields {
            pub _tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub _transformMask: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<crate::UnityEngine::Transform>, crate::UnityEngine::Vector3>>>,
            pub _baseRotations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Quaternion>>,
            pub _xRotationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _yRotationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _zRotationTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _xMirrored: bool,
            pub _yMirrored: bool,
            pub _zMirrored: bool,
            pub _transformMode: crate::GlobalNamespace::CompositeTransformMode,
        }
        types {
            #[cfg(feature = "LightRotationEventHandler+InitData")]
            pub InitData = crate::GlobalNamespace::LightRotationEventHandler_InitData;
        }
        methods {
            inst fn ApplyCurrentRotation();
            inst fn Cleanup();
            static fn ComputeTargetAngle(startAngle: f32, targetAngle: f32, loopCount: i32, rotationOrientation: crate::GlobalNamespace::LightRotationDirection) -> f32;
            inst fn HandleRotationEvent(currentEventData: __il::Gc<crate::GlobalNamespace::LightRotationBeatmapEventData>);
            static fn MaybeMirror(value: f32, mirrored: bool) -> f32;
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::LightRotationEventHandler_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>);
            inst fn ProcessAxisEvent(rotationTween: __il::Gc<crate::Tweening::FloatTween>, currentEventData: __il::Gc<crate::GlobalNamespace::LightRotationBeatmapEventData>);
            inst fn SetRotation(_cordl__: f32);
            static fn SetTweenData(tween: __il::Gc<crate::Tweening::FloatTween>, from: f32, to: f32, startTime: f32, endTime: f32, easeType: crate::GlobalNamespace::EaseType);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::LightRotationEventHandler_InitData>, tweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LightRotationEventHandler+InitData")]
cordl_type! {
    #[il2cpp("", "LightRotationEventHandler/InitData", feature = "LightRotationEventHandler+InitData")]
    class LightRotationEventHandler_InitData: __il::Il2CppObject {
        fields {
            pub xMirrored: bool,
            pub yMirrored: bool,
            pub zMirrored: bool,
            pub xTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub yTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub zTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub transformMode: crate::GlobalNamespace::CompositeTransformMode,
        }
        methods {
            ctor fn New(xMirrored: bool, yMirrored: bool, zMirrored: bool, xTransform: __il::Gc<crate::UnityEngine::Transform>, yTransform: __il::Gc<crate::UnityEngine::Transform>, zTransform: __il::Gc<crate::UnityEngine::Transform>, transformMode: crate::GlobalNamespace::CompositeTransformMode);
            inst fn _ctor(xMirrored: bool, yMirrored: bool, zMirrored: bool, xTransform: __il::Gc<crate::UnityEngine::Transform>, yTransform: __il::Gc<crate::UnityEngine::Transform>, zTransform: __il::Gc<crate::UnityEngine::Transform>, transformMode: crate::GlobalNamespace::CompositeTransformMode) = ".ctor";
        }
    }
}
