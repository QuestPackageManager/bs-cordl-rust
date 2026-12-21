use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Gizmo+GizmoTypeInfo")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Gizmo", "GizmoTypeInfo", feature = "Meta+XR+ImmersiveDebugger+Gizmo+GizmoTypeInfo")]
    struct GizmoTypeInfo {
        fields {
            pub RenderDelegate: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn _ctor(renderDelegate: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
        }
    }
}
