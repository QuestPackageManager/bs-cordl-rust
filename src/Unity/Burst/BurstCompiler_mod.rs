use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+BurstCompiler")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstCompiler", feature = "Unity+Burst+BurstCompiler")]
    class BurstCompiler: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Burst+BurstCompiler+BurstCompilerHelper")]
            pub BurstCompilerHelper = crate::Unity::Burst::BurstCompiler_BurstCompilerHelper;
            #[cfg(feature = "Unity+Burst+BurstCompiler+CommandBuilder")]
            pub CommandBuilder = crate::Unity::Burst::BurstCompiler_CommandBuilder;
            #[cfg(feature = "Unity+Burst+BurstCompiler+FakeDelegate")]
            pub FakeDelegate = crate::Unity::Burst::BurstCompiler_FakeDelegate;
            #[cfg(feature = "Unity+Burst+BurstCompiler+StaticTypeReinitAttribute")]
            pub StaticTypeReinitAttribute = crate::Unity::Burst::BurstCompiler_StaticTypeReinitAttribute;
        }
        methods {
            static fn AotCompilation(assemblyFolders: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, assemblyRoots: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, options: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn BeginCompilerCommand(cmd: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Unity::Burst::BurstCompiler_CommandBuilder>;
            static fn Cancel();
            static fn CompileDelegate<T>(delegateMethod: T) -> T;
            static fn CompileFunctionPointer<T>(delegateMethod: T) -> crate::Unity::Burst::FunctionPointer_1<T>;
            static fn CompileILPPMethod(burstMethodHandle: crate::System::RuntimeMethodHandle, managedMethodHandle: crate::System::RuntimeMethodHandle, delegateTypeHandle: crate::System::RuntimeTypeHandle) -> crate::System::IntPtr;
            static fn CompileILPPMethod2(burstMethodHandle: crate::System::RuntimeMethodHandle) -> crate::System::IntPtr;
            static fn CompileUnsafeStaticMethod(handle: crate::System::RuntimeMethodHandle) -> __il::Gc<__il::Il2CppObject>;
            static fn Compile_MethodInfo__cordl_bool__cordl_bool1(delegateObj: __il::Gc<__il::Il2CppObject>, methodInfo: __il::Gc<crate::System::Reflection::MethodInfo>, isFunctionPointer: bool, isILPostProcessing: bool) -> __il::Gc<__il::Il2CppObject> = "Compile";
            static fn Compile__cordl_bool0(delegateObj: __il::Gc<__il::Il2CppObject>, isFunctionPointer: bool) -> __il::Gc<__il::Il2CppObject> = "Compile";
            static fn Disable();
            static fn DummyMethod();
            static fn Enable();
            static fn GetExecutionMode() -> crate::Unity::Burst::BurstExecutionEnvironment;
            static fn GetILPPMethodFunctionPointer(ilppMethod: crate::System::IntPtr) -> __il::Gc<__il::Il2CppObject>;
            static fn GetILPPMethodFunctionPointer2(ilppMethod: crate::System::IntPtr, managedMethodHandle: crate::System::RuntimeMethodHandle, delegateTypeHandle: crate::System::RuntimeTypeHandle) -> __il::Gc<__il::Il2CppObject>;
            static fn InitialiseDebuggerHooks();
            static fn Initialize(assemblyFolders: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, ignoreAssemblies: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            static fn IsApiAvailable(apiName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsCurrentCompilationDone() -> bool;
            static fn IsHostEditorArm() -> bool;
            static fn IsLoadAdditionalLibrarySupported() -> bool;
            static fn NotifyAssemblyCompilationFinished(assemblyName: __il::Gc<__il::Il2CppString>, defines: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            static fn NotifyAssemblyCompilationNotRequired(assemblyName: __il::Gc<__il::Il2CppString>);
            static fn NotifyCompilationFinished();
            static fn NotifyCompilationStarted(assemblyFolders: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, ignoreAssemblies: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            static fn RequestSetProtocolVersion(version: i32) -> i32;
            static fn SendCommandToCompiler(commandName: __il::Gc<__il::Il2CppString>, commandArgs: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn SendRawCommandToCompiler(command: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn SetExecutionMode(mode: crate::Unity::Burst::BurstExecutionEnvironment);
            static fn SetProfilerCallbacks();
            static fn Shutdown();
            static fn TriggerRecompilation();
            static fn TriggerUnsafeStaticMethodRecompilation();
            static fn UnloadAdditionalLibraries();
            static fn VerifyDelegateHasCorrectUnmanagedFunctionPointerAttribute<T>(delegateMethod: T);
            static fn VerifyDelegateIsNotMulticast<T>(delegateMethod: T);
            static fn get_IsEnabled() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstCompiler+BurstCompilerHelper")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstCompiler/BurstCompilerHelper", feature = "Unity+Burst+BurstCompiler+BurstCompilerHelper")]
    class BurstCompiler_BurstCompilerHelper: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Burst+BurstCompiler+BurstCompilerHelper+IsBurstEnabledDelegate")]
            pub IsBurstEnabledDelegate = crate::Unity::Burst::BurstCompiler_BurstCompilerHelper_IsBurstEnabledDelegate;
        }
        methods {
            static fn DiscardedMethod(value: __il::ByRefMut<bool>);
            static fn IsBurstEnabled() -> bool;
            static fn IsCompiledByBurst(del: __il::Gc<crate::System::Delegate>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstCompiler+BurstCompilerHelper+IsBurstEnabledDelegate")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstCompiler/BurstCompilerHelper/IsBurstEnabledDelegate", feature = "Unity+Burst+BurstCompiler+BurstCompilerHelper+IsBurstEnabledDelegate")]
    class BurstCompiler_BurstCompilerHelper_IsBurstEnabledDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> bool;
            virtual(13) fn Invoke() -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstCompiler+CommandBuilder")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstCompiler/CommandBuilder", feature = "Unity+Burst+BurstCompiler+CommandBuilder")]
    class BurstCompiler_CommandBuilder: __il::Il2CppObject {
        fields {
            pub _builder: __il::Gc<crate::System::Text::StringBuilder>,
            pub _hasArgs: bool,
        }
        methods {
            inst fn And(sep: char) -> __il::Gc<crate::Unity::Burst::BurstCompiler_CommandBuilder>;
            inst fn Begin(cmd: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Unity::Burst::BurstCompiler_CommandBuilder>;
            ctor fn New();
            inst fn SendToCompiler() -> __il::Gc<__il::Il2CppString>;
            inst fn With_Il2CppString0(arg: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Unity::Burst::BurstCompiler_CommandBuilder> = "With";
            inst fn With_IntPtr1(arg: crate::System::IntPtr) -> __il::Gc<crate::Unity::Burst::BurstCompiler_CommandBuilder> = "With";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstCompiler+FakeDelegate")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstCompiler/FakeDelegate", feature = "Unity+Burst+BurstCompiler+FakeDelegate")]
    class BurstCompiler_FakeDelegate: __il::Il2CppObject {
        fields {
            pub _Method_k__BackingField: __il::Gc<crate::System::Reflection::MethodInfo>,
        }
        methods {
            ctor fn New(method: __il::Gc<crate::System::Reflection::MethodInfo>);
            inst fn _ctor(method: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
            inst fn get_Method() -> __il::Gc<crate::System::Reflection::MethodInfo>;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Burst+BurstCompiler+StaticTypeReinitAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst", "BurstCompiler/StaticTypeReinitAttribute", feature = "Unity+Burst+BurstCompiler+StaticTypeReinitAttribute")]
    class BurstCompiler_StaticTypeReinitAttribute: crate::System::Attribute {
        fields {
            pub reinitType: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(toReinit: __il::Gc<crate::System::Type>);
            inst fn _ctor(toReinit: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
