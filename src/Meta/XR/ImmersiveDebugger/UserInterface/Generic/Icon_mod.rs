use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Icon")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Icon", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Icon")]
    class Icon: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        fields {
            pub _image: __il::Gc<crate::UnityEngine::UI::RawImage>,
        }
        methods {
            ctor fn New();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _ctor() = ".ctor";
            inst fn get_RawImage() -> __il::Gc<crate::UnityEngine::UI::RawImage>;
            virtual(8) fn get_Texture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn set_Color(value: crate::UnityEngine::Color);
            inst fn set_RaycastTarget(value: bool);
            virtual(9) fn set_Texture(value: __il::Gc<crate::UnityEngine::Texture2D>);
        }
    }
}
