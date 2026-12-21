use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Hierarchy+GameObjectItem")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Hierarchy", "GameObjectItem", feature = "Meta+XR+ImmersiveDebugger+Hierarchy+GameObjectItem")]
    class GameObjectItem: crate::Meta::XR::ImmersiveDebugger::Hierarchy::ItemWithChildren_3<__il::Gc<crate::UnityEngine::GameObject>, __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::GameObjectItem>, __il::Gc<crate::UnityEngine::GameObject>> {
        fields {
            pub _components: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::ComponentItem>>>,
        }
        methods {
            virtual(12) fn BuildContent();
            inst fn BuildContentInternal();
            virtual(16) fn BuildHandle() -> crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle;
            virtual(13) fn ClearContent();
            virtual(17) fn CompareChildren(lhs: __il::Gc<crate::UnityEngine::GameObject>, rhs: __il::Gc<crate::UnityEngine::GameObject>) -> bool;
            virtual(18) fn FetchExpectedChildren() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_Label() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_Valid() -> bool;
        }
    }
}
