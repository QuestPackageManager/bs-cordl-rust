use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Hierarchy+SceneRegistry")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Hierarchy", "SceneRegistry", feature = "Meta+XR+ImmersiveDebugger+Hierarchy+SceneRegistry")]
    class SceneRegistry: crate::Meta::XR::ImmersiveDebugger::Hierarchy::ItemWithChildren_3<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::SceneItem>, crate::UnityEngine::SceneManagement::Scene> {
        methods {
            virtual(16) fn BuildHandle() -> crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle;
            virtual(17) fn CompareChildren(lhs: crate::UnityEngine::SceneManagement::Scene, rhs: crate::UnityEngine::SceneManagement::Scene) -> bool;
            virtual(18) fn FetchExpectedChildren() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::SceneManagement::Scene>>;
            ctor fn New();
            virtual(6) fn Register(parent: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>);
            virtual(5) fn Unregister();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_Label() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_Valid() -> bool;
        }
    }
}
