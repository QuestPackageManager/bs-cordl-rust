use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+DebugBar")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "DebugBar", feature = "Meta+XR+ImmersiveDebugger+UserInterface+DebugBar")]
    class DebugBar: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::OverlayCanvasPanel, marker = UnityObject {
        fields {
            pub _panels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::DebugPanel>>>,
            pub _panelToggles: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::DebugPanel>, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>>>,
            pub _buttonsAnchor: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _miniButtonsAnchor: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _time: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
        }
        methods {
            ctor fn New();
            inst fn OnPanelVisibilityChanged(controller: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn RegisterControl(buttonName: __il::Gc<__il::Il2CppString>, icon: __il::Gc<crate::UnityEngine::Texture2D>, callback: __il::Gc<crate::System::Action>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>;
            inst fn RegisterPanel(panel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::DebugPanel>);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
