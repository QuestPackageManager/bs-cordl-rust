use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+DiagnosticReport")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "DiagnosticReport", feature = "UnityEngine+XR+OpenXR+DiagnosticReport")]
    class DiagnosticReport: __il::Il2CppObject {
        consts {
            LibraryName: &'static str = "UnityOpenXR";
        }
        methods {
            static fn AddEventEntry(eventName: __il::Gc<__il::Il2CppString>, eventData: __il::Gc<__il::Il2CppString>);
            static fn AddSectionBreak(sectionHandle: u64);
            static fn AddSectionEntry(sectionHandle: u64, sectionEntry: __il::Gc<__il::Il2CppString>, sectionBody: __il::Gc<__il::Il2CppString>);
            static fn DumpReport(reason: __il::Gc<__il::Il2CppString>);
            static fn GenerateReport() -> __il::Gc<__il::Il2CppString>;
            static fn GetSection(sectionName: __il::Gc<__il::Il2CppString>) -> u64;
            static fn Internal_DumpReport_0() = "Internal_DumpReport";
            static fn Internal_DumpReport_Il2CppString1(reason: __il::Gc<__il::Il2CppString>) = "Internal_DumpReport";
            static fn Internal_GenerateReport() -> crate::System::IntPtr;
            static fn Internal_ReleaseReport(report: crate::System::IntPtr);
            ctor fn New();
            static fn StartReport();
            inst fn _ctor() = ".ctor";
        }
    }
}
