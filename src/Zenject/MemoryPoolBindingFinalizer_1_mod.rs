use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+MemoryPoolBindingFinalizer_1")]
cordl_type! {
    #[il2cpp("Zenject", "MemoryPoolBindingFinalizer`1", feature = "Zenject+MemoryPoolBindingFinalizer_1")]
    class MemoryPoolBindingFinalizer_1<TContract>: crate::Zenject::ProviderBindingFinalizer {
        fields {
            pub _poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>,
            pub _factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>,
        }
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>);
            virtual(6) fn OnFinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>, poolBindInfo: __il::Gc<crate::Zenject::MemoryPoolBindInfo>) = ".ctor";
        }
    }
}
