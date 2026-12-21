use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Internal+Runtime+Augments+RuntimeAugments")]
cordl_type! {
    #[il2cpp("Internal.Runtime.Augments", "RuntimeAugments", feature = "Internal+Runtime+Augments+RuntimeAugments")]
    class RuntimeAugments: __il::Il2CppObject {
        methods {
            static fn ReportUnhandledException(exception: __il::Gc<crate::System::Exception>);
            static fn get_Callbacks() -> __il::Gc<crate::Internal::Runtime::Augments::ReflectionExecutionDomainCallbacks>;
        }
    }
}
