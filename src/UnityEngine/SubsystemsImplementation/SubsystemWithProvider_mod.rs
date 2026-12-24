use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SubsystemsImplementation+SubsystemWithProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.SubsystemsImplementation", "SubsystemWithProvider", feature = "UnityEngine+SubsystemsImplementation+SubsystemWithProvider")]
    class SubsystemWithProvider: __il::Il2CppObject, contract = SubsystemWithProvider_Methods {
        implements {
            crate::UnityEngine::ISubsystem,
        }
        fields {
            pub _running_k__BackingField: bool,
            pub _providerBase_k__BackingField: __il::Gc<crate::UnityEngine::SubsystemsImplementation::SubsystemProvider>,
        }
        methods {
            inst fn Destroy();
            ctor fn New();
            abstract(9) fn OnDestroy();
            abstract(7) fn OnStart();
            abstract(8) fn OnStop();
            inst fn Start();
            inst fn Stop();
            inst fn _ctor() = ".ctor";
            inst fn get_providerBase() -> __il::Gc<crate::UnityEngine::SubsystemsImplementation::SubsystemProvider>;
            inst fn get_running() -> bool;
            inst fn set_running(value: bool);
        }
    }
}
