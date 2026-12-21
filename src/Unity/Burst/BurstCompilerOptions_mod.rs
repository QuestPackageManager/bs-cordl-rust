use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+BurstCompilerOptions")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstCompilerOptions", feature = "Unity+Burst+BurstCompilerOptions")]
    class BurstCompilerOptions: __il::Il2CppObject {
        fields {
            pub _enableBurstCompilation: bool,
            pub _enableBurstCompileSynchronously: bool,
            pub _enableBurstSafetyChecks: bool,
            pub _enableBurstTimings: bool,
            pub _enableBurstDebug: bool,
            pub _forceEnableBurstSafetyChecks: bool,
            pub _IsGlobal_k__BackingField: bool,
            pub _OptionsChanged_k__BackingField: __il::Gc<crate::System::Action>,
        }
        consts {
            BurstInitializeExternalsName: &'static str = "burst.initialize.externals";
            BurstInitializeName: &'static str = "burst.initialize";
            BurstInitializeStaticsName: &'static str = "burst.initialize.statics";
            CompilerCommandAotCompilation: &'static str = "$aot_compilation";
            CompilerCommandCancel: &'static str = "$cancel";
            CompilerCommandDirtyAllAssemblies: &'static str = "$dirty_all_assemblies";
            CompilerCommandDisableCompiler: &'static str = "$disable_compiler";
            CompilerCommandDomainReload: &'static str = "$domain_reload";
            CompilerCommandEnableCompiler: &'static str = "$enable_compiler";
            CompilerCommandGetTargetCpuFromHost: &'static str = "$get_target_cpu_from_host";
            CompilerCommandILPPCompilation: &'static str = "$ilpp_compilation";
            CompilerCommandInitialiseDebuggerCommmand: &'static str = "$load_debugger_interface";
            CompilerCommandInitialize: &'static str = "$initialize";
            CompilerCommandIsArmTestEnv: &'static str = "$is_arm_test_env";
            CompilerCommandIsCurrentCompilationDone: &'static str = "$is_current_compilation_done";
            CompilerCommandIsNativeApiAvailable: &'static str = "$is_native_api_available";
            CompilerCommandNotifyAssemblyCompilationFinished: &'static str = "$notify_assembly_compilation_finished";
            CompilerCommandNotifyAssemblyCompilationNotRequired: &'static str = "$notify_assembly_compilation_not_required";
            CompilerCommandNotifyCompilationFinished: &'static str = "$notify_compilation_finished";
            CompilerCommandNotifyCompilationStarted: &'static str = "$notify_compilation_started";
            CompilerCommandRequestInitialiseDebuggerCommmand: &'static str = "$request_debug_command";
            CompilerCommandRequestSetProtocolVersionEditor: &'static str = "$request_set_protocol_version_editor";
            CompilerCommandSetDefaultOptions: &'static str = "$set_default_options";
            CompilerCommandSetProfileCallbacks: &'static str = "$set_profile_callbacks";
            CompilerCommandSetProtocolVersionBurst: &'static str = "$set_protocol_version_burst";
            CompilerCommandShutdown: &'static str = "$shutdown";
            CompilerCommandTriggerRecompilation: &'static str = "$trigger_recompilation";
            CompilerCommandTriggerSetupRecompilation: &'static str = "$trigger_setup_recompilation";
            CompilerCommandUnloadBurstNatives: &'static str = "$unload_burst_natives";
            CompilerCommandVersionNotification: &'static str = "$version";
            DefaultLibraryName: &'static str = "lib_burst_generated";
            DisableCompilationArg: &'static str = "--burst-disable-compilation";
            ForceSynchronousCompilationArg: &'static str = "--burst-force-sync-compilation";
            OptionAlwaysCreateOutput: &'static str = "always-create-output=";
            OptionAotAssembly: &'static str = "assembly=";
            OptionAotAssemblyFolder: &'static str = "assembly-folder=";
            OptionAotDecodeFolder: &'static str = "decode-folder=";
            OptionAotEmitLlvmObjects: &'static str = "emit-llvm-objects";
            OptionAotKeepIntermediateFiles: &'static str = "keep-intermediate-files";
            OptionAotKeyFolder: &'static str = "key-folder=";
            OptionAotMethod: &'static str = "method=";
            OptionAotNoLink: &'static str = "nolink";
            OptionAotNoNativeToolchain: &'static str = "no-native-toolchain";
            OptionAotOnlyStaticMethods: &'static str = "only-static-methods";
            OptionAotOutputPath: &'static str = "output=";
            OptionAotPdbSearchPaths: &'static str = "pdb-search-paths=";
            OptionAotType: &'static str = "type=";
            OptionAssemblyDefines: &'static str = "assembly-defines=";
            OptionBackend: &'static str = "backend=";
            OptionBranchProtection: &'static str = "branch-protection=";
            OptionBurstcSwitch: &'static str = "+burstc";
            OptionCacheDirectory: &'static str = "cache-directory=";
            OptionChunkSize: &'static str = "chunk-size=";
            OptionCompilationId: &'static str = "compilation-id=";
            OptionCompilerThreads: &'static str = "threads=";
            OptionDebug: &'static str = "debug=";
            OptionDebugMode: &'static str = "debugMode";
            OptionDebugTrap: &'static str = "debugtrap";
            OptionDisableOpt: &'static str = "disable-opt";
            OptionDisableSafetyChecks: &'static str = "disable-safety-checks";
            OptionDisableStringInterpolationInExceptionMessages: &'static str = "disable-string-interpolation-in-exception-messages";
            OptionDisableVectors: &'static str = "disable-vectors";
            OptionDisableWarnings: &'static str = "disable-warnings=";
            OptionDiscardAssemblies: &'static str = "discard-assemblies=";
            OptionDump: &'static str = "dump=";
            OptionEnableAutoLayoutFallbackCheck: &'static str = "enable-autolayout-fallback-check";
            OptionEnableDirectExternalLinking: &'static str = "enable-direct-external-linking";
            OptionEnableFrameInfoRegistration: &'static str = "enable-frame-info-registration";
            OptionEnableInterpreter: &'static str = "enable-interpreter";
            OptionFastMath: &'static str = "fastmath";
            OptionFloatMode: &'static str = "float-mode=";
            OptionFloatPrecision: &'static str = "float-precision=";
            OptionForceDisableFrameInfoRegistration: &'static str = "force-disable-frame-info-registration";
            OptionFormat: &'static str = "format=";
            OptionGenerateLinkXml: &'static str = "generate-link-xml=";
            OptionGlobalSafetyChecksSetting: &'static str = "global-safety-checks-setting=";
            OptionGroup: &'static str = "group";
            OptionIncludeRootAssemblyReferences: &'static str = "include-root-assembly-references=";
            OptionJitCompilationPriority: &'static str = "compilation-priority=";
            OptionJitDisableAssemblyCaching: &'static str = "disable-assembly-caching";
            OptionJitDisableFunctionCaching: &'static str = "disable-function-caching";
            OptionJitEnableAssemblyCachingLogs: &'static str = "enable-assembly-caching-logs";
            OptionJitEnableSynchronousCompilation: &'static str = "enable-synchronous-compilation";
            OptionJitIsForFunctionPointer: &'static str = "is-for-function-pointer";
            OptionJitManagedDelegateHandle: &'static str = "managed-delegate-handle=";
            OptionJitManagedFunctionPointer: &'static str = "managed-function-pointer=";
            OptionJobMarshalling: &'static str = "generate-job-marshalling-methods";
            OptionLibraryOutputMode: &'static str = "library-output-mode=";
            OptionLinkerOptions: &'static str = "linker-options=";
            OptionLogTimings: &'static str = "log-timings";
            OptionMetaDataGeneration: &'static str = "meta-data-generation=";
            OptionMethodPrefix: &'static str = "method-prefix=";
            OptionMinimumOSVersion: &'static str = "minimum-os-version=";
            OptionOptForSize: &'static str = "opt-for-size";
            OptionOptLevel: &'static str = "opt-level=";
            OptionOutputMode: &'static str = "output-mode=";
            OptionPlatform: &'static str = "platform=";
            OptionPlatformConfiguration: &'static str = "platform-configuration=";
            OptionPrintLogOnMissingPInvokeCallbackAttribute: &'static str = "print-monopinvokecallbackmissing-message";
            OptionRootAssembly: &'static str = "root-assembly=";
            OptionSafetyChecks: &'static str = "safety-checks";
            OptionSaveExtraContext: &'static str = "save-extra-context";
            OptionStackProtector: &'static str = "stack-protector=";
            OptionStackProtectorBufferSize: &'static str = "stack-protector-buffer-size=";
            OptionStaticLinkage: &'static str = "generate-static-linkage-methods";
            OptionTarget: &'static str = "target=";
            OptionTargetFramework: &'static str = "target-framework=";
            OptionTempDirectory: &'static str = "temp-folder=";
            OptionValidateExternalToolChain: &'static str = "validate-external-tool-chain";
            OptionVerbose: &'static str = "verbose";
        }
        methods {
            static fn AddOption(builder: __il::Gc<crate::System::Text::StringBuilder>, option: __il::Gc<__il::Il2CppString>);
            static fn CheckIsSecondaryUnityProcess() -> bool;
            inst fn Clone() -> __il::Gc<crate::Unity::Burst::BurstCompilerOptions>;
            static fn DeserialiseCompilationOptionsSafe(from: __il::Gc<__il::Il2CppString>) -> crate::System::ValueTuple_3<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, __il::Gc<__il::Il2CppString>>;
            static fn GetBurstCompileAttribute(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::Unity::Burst::BurstCompileAttribute>;
            static fn GetOption(optionName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetOptions(attr: __il::Gc<crate::Unity::Burst::BurstCompileAttribute>, isForILPostProcessing: bool, isForCompilerClient: bool, deterministicCompilation: bool) -> __il::Gc<__il::Il2CppString>;
            static fn HasBurstCompileAttribute(member: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            inst fn MaybeTriggerRecompilation();
            static fn MergeAttributes(memberAttribute: __il::ByRefMut<__il::Gc<crate::Unity::Burst::BurstCompileAttribute>>, assemblyAttribute: __il::ByRef<__il::Gc<crate::Unity::Burst::BurstCompileAttribute>>);
            ctor fn New_0();
            ctor fn New__cordl_bool1(isGlobal: bool);
            inst fn OnOptionsChanged();
            static fn SerialiseCompilationOptionsSafe(roots: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, folders: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, options: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn TryGetAttribute_Assembly1(assembly: __il::Gc<crate::System::Reflection::Assembly>, attribute: __il::ByRefMut<__il::Gc<crate::Unity::Burst::BurstCompileAttribute>>) -> bool = "TryGetAttribute";
            static fn TryGetAttribute_MemberInfo0(member: __il::Gc<crate::System::Reflection::MemberInfo>, attribute: __il::ByRefMut<__il::Gc<crate::Unity::Burst::BurstCompileAttribute>>) -> bool = "TryGetAttribute";
            inst fn TryGetOptions(member: __il::Gc<crate::System::Reflection::MemberInfo>, flagsOut: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, isForILPostProcessing: bool, isForCompilerClient: bool, deterministicCompilation: bool) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(isGlobal: bool) = ".ctor";
            inst fn get_DisableOptimizations() -> bool;
            inst fn get_EnableBurstCompilation() -> bool;
            inst fn get_EnableBurstCompileSynchronously() -> bool;
            inst fn get_EnableBurstDebug() -> bool;
            inst fn get_EnableBurstSafetyChecks() -> bool;
            inst fn get_EnableBurstTimings() -> bool;
            inst fn get_EnableFastMath() -> bool;
            inst fn get_ForceEnableBurstSafetyChecks() -> bool;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsGlobal() -> bool;
            inst fn get_OptionsChanged() -> __il::Gc<crate::System::Action>;
            inst fn get_RequiresSynchronousCompilation() -> bool;
            inst fn set_DisableOptimizations(value: bool);
            inst fn set_EnableBurstCompilation(value: bool);
            inst fn set_EnableBurstCompileSynchronously(value: bool);
            inst fn set_EnableBurstDebug(value: bool);
            inst fn set_EnableBurstSafetyChecks(value: bool);
            inst fn set_EnableBurstTimings(value: bool);
            inst fn set_EnableFastMath(value: bool);
            inst fn set_ForceEnableBurstSafetyChecks(value: bool);
            inst fn set_OptionsChanged(value: __il::Gc<crate::System::Action>);
        }
    }
}
