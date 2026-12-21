use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+DebugMember")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "DebugMember", feature = "Meta+XR+ImmersiveDebugger+DebugMember")]
    class DebugMember: crate::UnityEngine::Scripting::PreserveAttribute {
        fields {
            pub GizmoType: crate::Meta::XR::ImmersiveDebugger::DebugGizmoType,
            pub ShowGizmoByDefault: bool,
            pub Color: crate::UnityEngine::Color,
            pub Tweakable: bool,
            pub Min: f32,
            pub Max: f32,
            pub Category: __il::Gc<__il::Il2CppString>,
            pub Description: __il::Gc<__il::Il2CppString>,
            pub DisplayName: __il::Gc<__il::Il2CppString>,
        }
        consts {
            DisplayNameTooltip: &'static str = "Optional name override to be used in the Inspector Panel";
        }
        methods {
            ctor fn New_DebugColor0(color: crate::Meta::XR::ImmersiveDebugger::DebugColor);
            ctor fn New_Il2CppString1(colorString: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_DebugColor0(color: crate::Meta::XR::ImmersiveDebugger::DebugColor) = ".ctor";
            inst fn _ctor_Il2CppString1(colorString: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
