use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Image")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Image", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Image")]
    class Image: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Icon, marker = UnityObject {
        fields {
            pub _watchTexture: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::WatchTexture>,
            pub _defaultHeight: f32,
        }
        methods {
            ctor fn New();
            inst fn Setup(watchTexture: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::WatchTexture>);
            inst fn Update();
            inst fn UpdateSize();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_Texture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            virtual(9) fn set_Texture(value: __il::Gc<crate::UnityEngine::Texture2D>);
        }
    }
}
