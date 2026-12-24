use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+CategoryButton")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "CategoryButton", feature = "Meta+XR+ImmersiveDebugger+UserInterface+CategoryButton")]
    class CategoryButton: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle, marker = UnityObject {
        fields {
            pub _category: crate::Meta::XR::ImmersiveDebugger::Manager::Category,
            pub _counter: i32,
            pub _label: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _subLabel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _flex: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
        }
        methods {
            ctor fn New();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _ctor() = ".ctor";
            inst fn get_Category() -> crate::Meta::XR::ImmersiveDebugger::Manager::Category;
            inst fn get_Counter() -> i32;
            inst fn set_Category(value: crate::Meta::XR::ImmersiveDebugger::Manager::Category);
            inst fn set_Counter(value: i32);
        }
    }
}
