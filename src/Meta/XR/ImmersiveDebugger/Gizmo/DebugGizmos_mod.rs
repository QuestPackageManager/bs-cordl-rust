use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Gizmo+DebugGizmos")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Gizmo", "DebugGizmos", feature = "Meta+XR+ImmersiveDebugger+Gizmo+DebugGizmos")]
    class DebugGizmos: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _points: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub _colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color>>,
            pub _index: i32,
            pub _addedSegmentSinceLastUpdate: bool,
            pub _polylineRenderer: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Gizmo::PolylineRenderer>,
        }
        types {
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+Gizmo+DebugGizmos+ColorScope")]
            pub ColorScope = crate::Meta::XR::ImmersiveDebugger::Gizmo::DebugGizmos_ColorScope;
        }
        methods {
            inst fn AddSegment(p0: crate::UnityEngine::Vector3, p1: crate::UnityEngine::Vector3, width: f32, color0: crate::UnityEngine::Color, color1: crate::UnityEngine::Color);
            inst fn ClearSegments();
            static fn DrawAxis_Pose_f32_1(pose: crate::UnityEngine::Pose, _cordl_size: f32) = "DrawAxis";
            static fn DrawAxis_Transform_f32_2(t: __il::Gc<crate::UnityEngine::Transform>, _cordl_size: f32) = "DrawAxis";
            static fn DrawAxis_Vector3_Quaternion_f32_0(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, _cordl_size: f32) = "DrawAxis";
            static fn DrawBox_Pose_f32__cordl_bool1(pose: crate::UnityEngine::Pose, width: f32, height: f32, depth: f32, isPivotTopSurface: bool) = "DrawBox";
            static fn DrawBox_Vector3_Quaternion_f32__cordl_bool0(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, width: f32, height: f32, depth: f32, isPivotTopSurface: bool) = "DrawBox";
            static fn DrawLine(p0: crate::UnityEngine::Vector3, p1: crate::UnityEngine::Vector3, t: __il::Gc<crate::UnityEngine::Transform>);
            static fn DrawPlane_Pose_f32_1(pose: crate::UnityEngine::Pose, width: f32, height: f32) = "DrawPlane";
            static fn DrawPlane_Vector3_Quaternion_f32_0(position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, width: f32, height: f32) = "DrawPlane";
            static fn DrawPoint(p0: crate::UnityEngine::Vector3, t: __il::Gc<crate::UnityEngine::Transform>);
            static fn DrawWireCube(center: crate::UnityEngine::Vector3, _cordl_size: f32, t: __il::Gc<crate::UnityEngine::Transform>);
            static fn Init();
            virtual(6) fn LateUpdate();
            ctor fn New();
            virtual(5) fn OnDisable();
            virtual(4) fn OnEnable();
            inst fn RenderSegments();
            inst fn _ctor() = ".ctor";
            static fn get_RenderSinglePass() -> bool;
            inst fn get_Renderer() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Gizmo::PolylineRenderer>;
            static fn get_Root() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Gizmo::DebugGizmos>;
            static fn set_RenderSinglePass(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Gizmo+DebugGizmos+ColorScope")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Gizmo", "DebugGizmos/ColorScope", feature = "Meta+XR+ImmersiveDebugger+Gizmo+DebugGizmos+ColorScope")]
    struct DebugGizmos_ColorScope {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _savedColor: crate::UnityEngine::Color,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(color: crate::UnityEngine::Color) = ".ctor";
        }
    }
}
