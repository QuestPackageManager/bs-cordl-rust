use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Gizmo+GizmoRendererManager")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Gizmo", "GizmoRendererManager", feature = "Meta+XR+ImmersiveDebugger+Gizmo+GizmoRendererManager")]
    class GizmoRendererManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _classType: __il::Gc<crate::System::Type>,
            pub _memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>,
            pub _isStatic: bool,
            pub _instanceCache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>,
            pub _gizmoType: crate::Meta::XR::ImmersiveDebugger::DebugGizmoType,
            pub _gizmoColor: crate::UnityEngine::Color,
            pub _renderers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Gizmo::GizmoRenderer>>>,
            pub _enabledInstances: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
        }
        methods {
            inst fn AddGizmoRenderer();
            inst fn GetState(instance: __il::Gc<crate::UnityEngine::Object>) -> bool;
            ctor fn New();
            inst fn SetState(instance: __il::Gc<crate::UnityEngine::Object>, state: bool);
            inst fn Setup(classType: __il::Gc<crate::System::Type>, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, gizmoType: crate::Meta::XR::ImmersiveDebugger::DebugGizmoType, gizmoColor: crate::UnityEngine::Color, instanceCache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>);
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
