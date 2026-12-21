use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DecoratorToChoiceFromBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "DecoratorToChoiceFromBinder`1", feature = "Zenject+DecoratorToChoiceFromBinder_1")]
    class DecoratorToChoiceFromBinder_1<TContract>: __il::Il2CppObject {
        fields {
            pub _bindContainer: __il::Gc<crate::Zenject::DiContainer>,
            pub _bindInfo: __il::Gc<crate::Zenject::BindInfo>,
            pub _factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>,
        }
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn With<TConcrete>() -> __il::Gc<crate::Zenject::FactoryFromBinder_2<TContract, TConcrete>>;
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}
