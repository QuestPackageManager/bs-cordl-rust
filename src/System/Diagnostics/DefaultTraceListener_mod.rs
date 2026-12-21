use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+DefaultTraceListener")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "DefaultTraceListener", feature = "System+Diagnostics+DefaultTraceListener")]
    class DefaultTraceListener: crate::System::Diagnostics::TraceListener {
        fields {
            pub logFileName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn GetPrefix(var: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(11) fn Write(message: __il::Gc<__il::Il2CppString>);
            inst fn WriteDebugString(message: __il::Gc<__il::Il2CppString>);
            inst fn WriteImpl(message: __il::Gc<__il::Il2CppString>);
            virtual(13) fn WriteLine(message: __il::Gc<__il::Il2CppString>);
            inst fn WriteLogFile(message: __il::Gc<__il::Il2CppString>, logFile: __il::Gc<__il::Il2CppString>);
            inst fn WriteMonoTrace(message: __il::Gc<__il::Il2CppString>);
            inst fn WritePrefix();
            static fn WriteWindowsDebugString(message: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_LogFileName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
