use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+DependencyInjector")]
cordl_type! {
    #[il2cpp("Mono", "DependencyInjector", feature = "Mono+DependencyInjector")]
    class DependencyInjector: __il::Il2CppObject {
        methods {
            static fn ReflectionLoad() -> __il::Gc<crate::Mono::ISystemDependencyProvider>;
            static fn Register(provider: __il::Gc<crate::Mono::ISystemDependencyProvider>);
            static fn get_SystemProvider() -> __il::Gc<crate::Mono::ISystemDependencyProvider>;
        }
    }
}
