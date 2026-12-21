use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+EarlyInitHelpers")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "EarlyInitHelpers", feature = "Unity+Jobs+EarlyInitHelpers")]
    class EarlyInitHelpers: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Jobs+EarlyInitHelpers+EarlyInitFunction")]
            pub EarlyInitFunction = crate::Unity::Jobs::EarlyInitHelpers_EarlyInitFunction;
        }
        methods {
            static fn AddEarlyInitFunction(func: __il::Gc<crate::Unity::Jobs::EarlyInitHelpers_EarlyInitFunction>);
            static fn FlushEarlyInits();
            static fn JobReflectionDataCreationFailed(ex: __il::Gc<crate::System::Exception>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Jobs+EarlyInitHelpers+EarlyInitFunction")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "EarlyInitHelpers/EarlyInitFunction", feature = "Unity+Jobs+EarlyInitHelpers+EarlyInitFunction")]
    class EarlyInitHelpers_EarlyInitFunction: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
