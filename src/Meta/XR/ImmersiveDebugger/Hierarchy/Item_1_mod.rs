use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Hierarchy+Item_1")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Hierarchy", "Item`1", feature = "Meta+XR+ImmersiveDebugger+Hierarchy+Item_1")]
    class Item_1<T>: crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item, fields_at = 0x39, contract = Item_1_Methods {
        fields {
            pub _owner: T,
        }
        methods {
            abstract(16) fn BuildHandle() -> crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle;
            ctor fn New();
            inst fn SetOwner(owner: T);
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_Owner() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_TypedOwner() -> T;
        }
    }
}
