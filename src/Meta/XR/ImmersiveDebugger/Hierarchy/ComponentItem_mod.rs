use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Hierarchy+ComponentItem")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Hierarchy", "ComponentItem", feature = "Meta+XR+ImmersiveDebugger+Hierarchy+ComponentItem")]
    class ComponentItem: crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item_1<__il::Gc<crate::UnityEngine::Component>> {
        methods {
            virtual(16) fn BuildHandle() -> crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Category() -> crate::Meta::XR::ImmersiveDebugger::Manager::Category;
            virtual(8) fn get_Label() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_Valid() -> bool;
        }
    }
}
