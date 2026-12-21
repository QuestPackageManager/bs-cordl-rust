use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Log")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Log", feature = "UnityEngine+ProBuilder+Log")]
    class Log: __il::Il2CppObject {
        consts {
            k_ProBuilderLogFileName: &'static str = "ProBuilderLog.txt";
        }
        methods {
            static fn ClearLogFile();
            static fn Debug_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = "Debug";
            static fn Debug_Il2CppString_Il2CppArray2(format: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Debug";
            static fn Debug_T0<T>(value: T) = "Debug";
            static fn DoPrint(message: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType);
            static fn Error_Il2CppArray0(format: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Error";
            static fn Error_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = "Error";
            static fn Info_Il2CppArray0(format: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Info";
            static fn Info_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = "Info";
            static fn NotNull<T>(obj: T, message: __il::Gc<__il::Il2CppString>);
            static fn PopLogLevel();
            static fn PrintToConsole(message: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType);
            static fn PrintToFile(message: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>);
            static fn PushLogLevel(level: crate::UnityEngine::ProBuilder::LogLevel);
            static fn SetLogFile(path: __il::Gc<__il::Il2CppString>);
            static fn SetLogLevel(level: crate::UnityEngine::ProBuilder::LogLevel);
            static fn SetOutput(output: crate::UnityEngine::ProBuilder::LogOutput);
            static fn Warning_Il2CppArray0(format: __il::Gc<__il::Il2CppString>, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Warning";
            static fn Warning_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = "Warning";
            static fn Watch<T, K>(key: T, value: K);
        }
    }
}
