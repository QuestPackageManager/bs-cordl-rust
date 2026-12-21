use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+ProxyFlex_2")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "ProxyFlex`2", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+ProxyFlex_2")]
    class ProxyFlex_2<ControllerType, ProxyControllerType>: __il::Il2CppObject {
        fields {
            pub _maximumNumberOfProxies: i32,
            pub _targetsDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<ControllerType, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ProxyController_1<ControllerType>>>>,
            pub _scrollView: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollView>,
            pub _proxyChildren: __il::Gc<crate::System::Collections::Generic::List_1<ProxyControllerType>>,
            pub _Dirty_k__BackingField: bool,
            pub _before: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>,
            pub _after: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>,
            pub _childrenLayoutStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle>,
            pub _lastScroll: f32,
        }
        methods {
            inst fn AppendProxy() -> ProxyControllerType;
            inst fn Clear();
            inst fn ComputeHeight(startIndex: i32, endIndex: i32) -> f32;
            inst fn ComputeStartHeightFromProgress(progress: f32) -> f32;
            inst fn ComputeTotalHeight() -> f32;
            inst fn ComputeTotalUsefulHeight() -> f32;
            inst fn Fill();
            inst fn GetItemIndexAtHeight(height: f32) -> i32;
            inst fn HasScrolledEnough() -> bool;
            ctor fn New(numberOfInstantiatedControllers: i32, maximumNumberOfProxies: i32, layoutStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle>, scrollView: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollView>);
            inst fn RemoveProxy(proxy: ProxyControllerType);
            inst fn Update();
            inst fn _ctor(numberOfInstantiatedControllers: i32, maximumNumberOfProxies: i32, layoutStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle>, scrollView: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ScrollView>) = ".ctor";
            inst fn get_Dirty() -> bool;
            inst fn get_Flex() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>;
            inst fn get_NumberOfControllers() -> i32;
            inst fn get_NumberOfProxies() -> i32;
            inst fn set_Dirty(value: bool);
        }
    }
}
