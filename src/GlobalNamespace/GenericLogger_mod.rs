use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GenericLogger")]
cordl_type! {
    #[il2cpp("", "GenericLogger", feature = "GenericLogger")]
    class GenericLogger: __il::Il2CppObject {
        consts {
            kVerboseLogDefineSymbol: &'static str = "BG_VERBOSE_LOGGING";
        }
        types {
            #[cfg(feature = "GenericLogger+ScopedStopwatch")]
            pub ScopedStopwatch = crate::GlobalNamespace::GenericLogger_ScopedStopwatch;
        }
        methods {
            static fn Format(logger: __il::Gc<crate::GlobalNamespace::IVerboseLogger>, message: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn LogWithTimestamp(message: __il::Gc<__il::Il2CppString>);
            static fn Log_IVerboseLogger0(logger: __il::Gc<crate::GlobalNamespace::IVerboseLogger>, message: __il::Gc<__il::Il2CppString>) = "Log";
            static fn Log_T1<T>(logger: T, message: __il::Gc<__il::Il2CppString>) = "Log";
        }
    }
}
#[cfg(feature = "cordl_class_GenericLogger+ScopedStopwatch")]
cordl_type! {
    #[il2cpp("", "GenericLogger/ScopedStopwatch", feature = "GenericLogger+ScopedStopwatch")]
    class GenericLogger_ScopedStopwatch: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _processName: __il::Gc<__il::Il2CppString>,
            pub _stopwatch: __il::Gc<crate::System::Diagnostics::Stopwatch>,
        }
        methods {
            inst fn Dispose();
            ctor fn New(processName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(processName: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
