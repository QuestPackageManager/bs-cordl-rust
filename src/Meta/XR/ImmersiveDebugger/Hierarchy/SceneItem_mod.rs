use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Hierarchy+SceneItem")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Hierarchy", "SceneItem", feature = "Meta+XR+ImmersiveDebugger+Hierarchy+SceneItem")]
    class SceneItem: crate::Meta::XR::ImmersiveDebugger::Hierarchy::ItemWithChildren_3<crate::UnityEngine::SceneManagement::Scene, __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::GameObjectItem>, __il::Gc<crate::UnityEngine::GameObject>> {
        methods {
            virtual(16) fn BuildHandle() -> crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle;
            virtual(17) fn CompareChildren(lhs: __il::Gc<crate::UnityEngine::GameObject>, rhs: __il::Gc<crate::UnityEngine::GameObject>) -> bool;
            virtual(18) fn FetchExpectedChildren() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_Label() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_Valid() -> bool;
        }
    }
}
