use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+ProxyController_1")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "ProxyController`1", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+ProxyController_1")]
    class ProxyController_1<ControllerType>: __il::Il2CppObject, contract = ProxyController_1_Methods {
        fields {
            pub _Target_k__BackingField: ControllerType,
        }
        methods {
            abstract(4) fn Fill_1() = "Fill";
            inst fn Fill_ControllerType_Dictionary_2_0(target: ControllerType, targets: __il::Gc<crate::System::Collections::Generic::Dictionary_2<ControllerType, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ProxyController_1<ControllerType>>>>) = "Fill";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Target() -> ControllerType;
            inst fn set_Target(value: ControllerType);
        }
    }
}
