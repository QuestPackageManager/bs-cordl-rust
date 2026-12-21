use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SubsystemsImplementation+SubsystemDescriptorStore")]
cordl_type! {
    #[il2cpp("UnityEngine.SubsystemsImplementation", "SubsystemDescriptorStore", feature = "UnityEngine+SubsystemsImplementation+SubsystemDescriptorStore")]
    class SubsystemDescriptorStore: __il::Il2CppObject {
        methods {
            static fn AddDescriptorSubset<TBaseTypeInList, TQueryType>(copyFrom: __il::Gc<crate::System::Collections::Generic::List_1<TBaseTypeInList>>, copyTo: __il::Gc<crate::System::Collections::Generic::List_1<TQueryType>>);
            static fn ClearManagedDescriptors();
            static fn GetSubsystemDescriptors<T>(descriptors: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            static fn InitializeManagedDescriptor(ptr: crate::System::IntPtr, desc: __il::Gc<crate::UnityEngine::IntegratedSubsystemDescriptor>);
            static fn RegisterDeprecatedDescriptor(descriptor: __il::Gc<crate::UnityEngine::SubsystemDescriptor>);
            static fn RegisterDescriptor<TDescriptor, TBaseTypeInList>(descriptor: TDescriptor, storeInList: __il::Gc<crate::System::Collections::Generic::List_1<TBaseTypeInList>>);
            static fn ReportSingleSubsystemAnalytics(id: __il::Gc<__il::Il2CppString>);
            static fn ReportSingleSubsystemAnalytics_Injected(id: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
        }
    }
}
