use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+DebugManagerAddon_1")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "DebugManagerAddon`1", feature = "Meta+XR+ImmersiveDebugger+Manager+DebugManagerAddon_1")]
    class DebugManagerAddon_1<Type>: __il::Il2CppObject, contract = DebugManagerAddon_1_Methods {
        fields {
            pub _instanceCache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>,
            pub _subDebugManagers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::IDebugManager>>>,
        }
        methods {
            static fn Destroy();
            static fn Init();
            inst fn InitSubManagers();
            ctor fn New();
            inst fn OnReady(debugManager: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::DebugManager>);
            virtual(5) fn OnReadyInternal();
            inst fn Setup();
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> Type;
            abstract(4) fn get_Method() -> crate::Meta::XR::ImmersiveDebugger::Telemetry_Method;
            static fn get__subManagersToInitialize() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::IDebugManager>>>;
        }
    }
}
