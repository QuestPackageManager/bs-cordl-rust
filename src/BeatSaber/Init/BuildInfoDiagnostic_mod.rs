use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Init+BuildInfoDiagnostic")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "BuildInfoDiagnostic", feature = "BeatSaber+Init+BuildInfoDiagnostic")]
    class BuildInfoDiagnostic: __il::Il2CppObject {
        methods {
            static fn CollectAndFormat() -> __il::Gc<__il::Il2CppString>;
            static fn Format(gameVersion: __il::Gc<__il::Il2CppString>, contentVersion: __il::Gc<__il::Il2CppString>, buildId: u64, platform: __il::Gc<__il::Il2CppString>, platformVersion: __il::Gc<__il::Il2CppString>, prerelease: __il::Gc<__il::Il2CppString>, buildLabel: __il::Gc<__il::Il2CppString>, unityVersion: __il::Gc<__il::Il2CppString>, buildGuid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
