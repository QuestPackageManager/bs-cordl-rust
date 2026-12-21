use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+Logger")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "Logger", feature = "Meta+XR+MultiplayerBlocks+Colocation+Logger")]
    class Logger: __il::Il2CppObject {
        methods {
            static fn GetPrefixMessage(logLevel: crate::Meta::XR::MultiplayerBlocks::Colocation::LogLevel) -> __il::Gc<__il::Il2CppString>;
            static fn Log(message: __il::Gc<__il::Il2CppString>, logLevel: crate::Meta::XR::MultiplayerBlocks::Colocation::LogLevel);
            static fn LogError(message: __il::Gc<__il::Il2CppString>);
            static fn LogInfo(message: __il::Gc<__il::Il2CppString>);
            static fn LogSharedSpatialAnchorsError(message: __il::Gc<__il::Il2CppString>);
            static fn LogVerbose(message: __il::Gc<__il::Il2CppString>);
            static fn LogWarning(message: __il::Gc<__il::Il2CppString>);
            static fn SetAllLogsVisibility(value: bool);
            static fn SetLogLevelVisibility(logLevel: crate::Meta::XR::MultiplayerBlocks::Colocation::LogLevel, value: bool);
        }
    }
}
