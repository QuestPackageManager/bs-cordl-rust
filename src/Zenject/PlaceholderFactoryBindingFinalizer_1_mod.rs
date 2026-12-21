use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PlaceholderFactoryBindingFinalizer_1")]
cordl_type! {
    #[il2cpp("Zenject", "PlaceholderFactoryBindingFinalizer`1", feature = "Zenject+PlaceholderFactoryBindingFinalizer_1")]
    class PlaceholderFactoryBindingFinalizer_1<TContract>: crate::Zenject::ProviderBindingFinalizer {
        fields {
            pub _factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>,
        }
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            virtual(6) fn OnFinalizeBinding(container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}
