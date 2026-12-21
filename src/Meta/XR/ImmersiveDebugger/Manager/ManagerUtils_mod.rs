use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+ManagerUtils")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "ManagerUtils", feature = "Meta+XR+ImmersiveDebugger+Manager+ManagerUtils")]
    class ManagerUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+Manager+ManagerUtils+RegisterMember_1")]
            pub RegisterMember_1<T> = crate::Meta::XR::ImmersiveDebugger::Manager::ManagerUtils_RegisterMember_1<T>;
        }
        methods {
            static fn RebuildInspectorForType<T>(panel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IDebugUIPanel>, cache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>, _cordl_type: __il::Gc<crate::System::Type>, memberPairs: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<T, __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>>>>, memberRegistration: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::ManagerUtils_RegisterMember_1<T>>);
        }
    }
}
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+ManagerUtils+RegisterMember_1")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "ManagerUtils/RegisterMember`1", feature = "Meta+XR+ImmersiveDebugger+Manager+ManagerUtils+RegisterMember_1")]
    class ManagerUtils_RegisterMember_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(memberController: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IMember>, member: T, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(memberController: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IMember>, member: T, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
