use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_XRSystemStateEventsDebugger")]
cordl_type! {
    #[il2cpp("", "XRSystemStateEventsDebugger", feature = "XRSystemStateEventsDebugger")]
    class XRSystemStateEventsDebugger: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IVerboseLogger,
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleSystemStateChange(eventType: crate::GlobalNamespace::XRSystemEventType);
            inst fn Initialize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_loggerPrefix() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
