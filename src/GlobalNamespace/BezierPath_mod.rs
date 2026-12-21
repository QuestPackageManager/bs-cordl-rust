use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BezierPath")]
cordl_type! {
    #[il2cpp("", "BezierPath", feature = "BezierPath")]
    class BezierPath: __il::Il2CppObject {
        fields {
            pub bezierPathWasModifiedEvent: __il::Gc<crate::System::Action>,
            pub _points: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
            pub _controlMode: crate::GlobalNamespace::BezierPath_ControlMode,
            pub _perAnchorNormalsAngle: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub _neighbourDistances: __il::Gc<__il::Il2CppArray<f32>>,
        }
        consts {
            kAutoControlLength: f32 = 0.3f32;
        }
        types {
            #[cfg(feature = "BezierPath+ControlMode")]
            pub ControlMode = crate::GlobalNamespace::BezierPath_ControlMode;
        }
        methods {
            inst fn AddSegmentToEnd(anchorPos: crate::UnityEngine::Vector3);
            inst fn AutoSetAllAffectedControlPoints(updatedAnchorIndex: i32);
            inst fn AutoSetAllControlPoints();
            inst fn AutoSetAnchorControlPoints(anchorIndex: i32);
            inst fn AutoSetStartAndEndControls();
            inst fn GetAnchorNormalAngle(anchorIndex: i32) -> f32;
            inst fn GetPoint(i: i32) -> crate::UnityEngine::Vector3;
            inst fn GetPointsInSegment_ByRefMut_ByRefMut_ByRefMut1(segmentIndex: i32, p0: __il::ByRefMut<crate::UnityEngine::Vector3>, p1: __il::ByRefMut<crate::UnityEngine::Vector3>, p2: __il::ByRefMut<crate::UnityEngine::Vector3>, p3: __il::ByRefMut<crate::UnityEngine::Vector3>) = "GetPointsInSegment";
            inst fn GetPointsInSegment_i32_ByRefMut0(segmentIndex: i32, points: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>>) = "GetPointsInSegment";
            inst fn LoopIndex(i: i32) -> i32;
            ctor fn New(centre: crate::UnityEngine::Vector3, initTwoSegments: bool);
            inst fn NotifyPathModified();
            inst fn SetAnchorNormalAngle(anchorIndex: i32, angle: f32);
            inst fn SetPoint(i: i32, localPosition: crate::UnityEngine::Vector3, suppressPathModified: bool);
            inst fn UpdateByAnchorPoints(points: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::UnityEngine::Vector3>>);
            inst fn UpdateControlPoints(points: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::UnityEngine::Vector3>>);
            inst fn _ctor(centre: crate::UnityEngine::Vector3, initTwoSegments: bool) = ".ctor";
            inst fn add_bezierPathWasModifiedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_Item(i: i32) -> crate::UnityEngine::Vector3;
            inst fn get_anchorPointsCount() -> i32;
            inst fn get_controlPointMode() -> crate::GlobalNamespace::BezierPath_ControlMode;
            inst fn get_pointsCount() -> i32;
            inst fn get_segmentsCount() -> i32;
            inst fn remove_bezierPathWasModifiedEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_controlPointMode(value: crate::GlobalNamespace::BezierPath_ControlMode);
        }
    }
}
#[cfg(feature = "cordl_class_BezierPath+ControlMode")]
cordl_type! {
    #[il2cpp("", "BezierPath/ControlMode")]
    enum BezierPath_ControlMode: i32 {
        Aligned = 0i32,
        Automatic = 3i32,
        Free = 2i32,
        Mirrored = 1i32,
    }
}
