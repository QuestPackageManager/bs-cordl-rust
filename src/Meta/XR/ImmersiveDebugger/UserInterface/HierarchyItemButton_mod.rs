use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+HierarchyItemButton")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "HierarchyItemButton", feature = "Meta+XR+ImmersiveDebugger+UserInterface+HierarchyItemButton")]
    class HierarchyItemButton: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex, marker = UnityObject {
        fields {
            pub _item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>,
            pub _counter: i32,
            pub _label: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ToggleWithLabel>,
            pub _foldout: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _previousEnabledState: bool,
        }
        methods {
            ctor fn New();
            inst fn OnStateChanged(state: bool);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn Update();
            inst fn UpdateGameObjectState__cordl_bool0(force: bool) = "UpdateGameObjectState";
            inst fn UpdateGameObjectState__cordl_bool1(state: bool, force: bool) = "UpdateGameObjectState";
            inst fn _ctor() = ".ctor";
            inst fn get_Counter() -> i32;
            inst fn get_Foldout() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>;
            inst fn get_Item() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>;
            inst fn get_Label() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ToggleWithLabel>;
            inst fn set_Counter(value: i32);
            inst fn set_Item(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>);
        }
    }
}
