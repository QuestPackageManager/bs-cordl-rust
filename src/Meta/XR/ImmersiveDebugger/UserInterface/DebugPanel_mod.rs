use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+DebugPanel")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "DebugPanel", feature = "Meta+XR+ImmersiveDebugger+UserInterface+DebugPanel")]
    class DebugPanel: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::OverlayCanvasPanel, marker = UnityObject {
        fields {
            pub _title: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _closeIcon: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ButtonWithIcon>,
            pub _Icon_k__BackingField: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        consts {
            DynamicPixelsPerUnit: f32 = 10f32;
        }
        methods {
            ctor fn New();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _ctor() = ".ctor";
            inst fn get_Icon() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn get_Title() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Icon(value: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn set_Title(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
