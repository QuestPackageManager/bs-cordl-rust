use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Inspector")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "Inspector", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Inspector")]
    class Inspector: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        implements {
            crate::Meta::XR::ImmersiveDebugger::UserInterface::IInspector,
        }
        fields {
            pub _instanceHandle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle,
            pub _title: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ToggleWithLabel>,
            pub _flex: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _background: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _registry: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Reflection::MemberInfo>, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Member>>>,
            pub _backgroundImageStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
            pub _foldout: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>,
            pub _previousEnabledState: bool,
        }
        methods {
            inst fn GetMember(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IMember>;
            ctor fn New();
            inst fn OnStateChanged(state: bool);
            virtual(4) fn OnTransparencyChanged();
            inst fn RegisterMember(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, attribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IMember>;
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn Update();
            inst fn UpdateBackground(transparent: bool);
            inst fn UpdateInstanceState__cordl_bool0(force: bool) = "UpdateInstanceState";
            inst fn UpdateInstanceState__cordl_bool1(state: bool, force: bool) = "UpdateInstanceState";
            inst fn _ctor() = ".ctor";
            inst fn get_Foldout() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Toggle>;
            inst fn get_InstanceHandle() -> crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle;
            inst fn get_Title() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_InstanceHandle(value: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle);
            inst fn set_Title(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
