use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+SeverityEntry")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "SeverityEntry", feature = "Meta+XR+ImmersiveDebugger+UserInterface+SeverityEntry")]
    class SeverityEntry: __il::Il2CppObject {
        fields {
            pub _owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Console>,
            pub _button: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _countLabel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _count: i32,
            pub _PillStyle_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
        }
        methods {
            ctor fn New(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Console>, label: __il::Gc<__il::Il2CppString>, icon: __il::Gc<crate::UnityEngine::Texture2D>, imageStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>, pillStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn Reset();
            inst fn _ctor(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Console>, label: __il::Gc<__il::Il2CppString>, icon: __il::Gc<crate::UnityEngine::Texture2D>, imageStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>, pillStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Owner() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Console>;
            inst fn get_PillStyle() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>;
            inst fn get_ShouldShow() -> bool;
            inst fn set_Count(value: i32);
            inst fn set_ShouldShow(value: bool);
        }
    }
}
