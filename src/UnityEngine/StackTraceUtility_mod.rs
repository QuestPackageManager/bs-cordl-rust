use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+StackTraceUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "StackTraceUtility", feature = "UnityEngine+StackTraceUtility")]
    class StackTraceUtility: __il::Il2CppObject {
        methods {
            static fn ExtractFormattedStackTrace(stackFrames: __il::Gc<crate::System::Diagnostics::StackTrace>) -> __il::Gc<__il::Il2CppString>;
            static fn ExtractStackTrace() -> __il::Gc<__il::Il2CppString>;
            static fn ExtractStringFromExceptionInternal(exceptiono: __il::Gc<__il::Il2CppObject>, message: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, stackTrace: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn SetProjectFolder(folder: __il::Gc<__il::Il2CppString>);
        }
    }
}
