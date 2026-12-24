use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Hierarchy+Item")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Hierarchy", "Item", feature = "Meta+XR+ImmersiveDebugger+Hierarchy+Item")]
    class Item: __il::Il2CppObject, contract = Item_Methods {
        fields {
            pub _parent: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>,
            pub _depth: i32,
            pub _handle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle,
            pub _Dirty_k__BackingField: bool,
        }
        methods {
            virtual(14) fn BuildChildren();
            virtual(12) fn BuildContent();
            inst fn Clear();
            virtual(15) fn ClearChildren();
            virtual(13) fn ClearContent();
            virtual(11) fn ComputeNeedsRefresh() -> bool;
            virtual(9) fn ComputeNumberOfChildren() -> i32;
            ctor fn New();
            virtual(6) fn Register(parent: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>);
            virtual(5) fn Unregister();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Category() -> crate::Meta::XR::ImmersiveDebugger::Manager::Category;
            inst fn get_Depth() -> i32;
            inst fn get_Dirty() -> bool;
            inst fn get_Handle() -> crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle;
            inst fn get_Id() -> i32;
            abstract(8) fn get_Label() -> __il::Gc<__il::Il2CppString>;
            abstract(7) fn get_Owner() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Parent() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>;
            abstract(10) fn get_Valid() -> bool;
            inst fn set_Dirty(value: bool);
        }
    }
}
