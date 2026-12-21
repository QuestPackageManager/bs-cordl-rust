use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ProviderUtil")]
cordl_type! {
    #[il2cpp("Zenject", "ProviderUtil", feature = "Zenject+ProviderUtil")]
    class ProviderUtil: __il::Il2CppObject {
        methods {
            static fn GetTypeToInstantiate(contractType: __il::Gc<crate::System::Type>, concreteType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
        }
    }
}
