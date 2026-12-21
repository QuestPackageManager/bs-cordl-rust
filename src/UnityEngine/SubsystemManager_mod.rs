use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SubsystemManager")]
cordl_type! {
    #[il2cpp("UnityEngine", "SubsystemManager", feature = "UnityEngine+SubsystemManager")]
    class SubsystemManager: __il::Il2CppObject {
        methods {
            static fn AddSubsystemSubset<TBaseTypeInList, TQueryType>(copyFrom: __il::Gc<crate::System::Collections::Generic::List_1<TBaseTypeInList>>, copyTo: __il::Gc<crate::System::Collections::Generic::List_1<TQueryType>>);
            static fn ClearSubsystems();
            static fn GetIntegratedSubsystemByPtr(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::IntegratedSubsystem>;
            static fn GetSubsystemDescriptors<T>(descriptors: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            static fn GetSubsystems<T>(subsystems: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            static fn InitializeIntegratedSubsystem(ptr: crate::System::IntPtr, subsystem: __il::Gc<crate::UnityEngine::IntegratedSubsystem>);
            static fn ReloadSubsystemsCompleted();
            static fn ReloadSubsystemsStarted();
            static fn RemoveDeprecatedSubsystem(subsystem: __il::Gc<crate::UnityEngine::Subsystem>) -> bool;
            static fn RemoveIntegratedSubsystemByPtr(ptr: crate::System::IntPtr);
            static fn RemoveStandaloneSubsystem(subsystem: __il::Gc<crate::UnityEngine::SubsystemsImplementation::SubsystemWithProvider>) -> bool;
            static fn StaticConstructScriptingClassMap();
        }
    }
}
