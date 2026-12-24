use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+IInspector")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "IInspector", feature = "Meta+XR+ImmersiveDebugger+UserInterface+IInspector")]
    interface IInspector, contract = IInspector_Methods {
        methods {
            virtual(1) fn GetMember(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IMember>;
            virtual(0) fn RegisterMember(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IMember>;
        }
    }
}
