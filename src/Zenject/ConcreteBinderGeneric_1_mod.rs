use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ConcreteBinderGeneric_1")]
cordl_type! {
    #[il2cpp("Zenject", "ConcreteBinderGeneric`1", feature = "Zenject+ConcreteBinderGeneric_1")]
    class ConcreteBinderGeneric_1<TContract>: crate::Zenject::FromBinderGeneric_1<TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>);
            inst fn ToSelf() -> __il::Gc<crate::Zenject::FromBinderGeneric_1<TContract>>;
            inst fn To_0<TConcrete>() -> __il::Gc<crate::Zenject::FromBinderGeneric_1<TConcrete>> = "To";
            inst fn To_Action_1_3(generator: __il::Gc<crate::System::Action_1<__il::Gc<crate::Zenject::ConventionSelectTypesBinder>>>) -> __il::Gc<crate::Zenject::FromBinderNonGeneric> = "To";
            inst fn To_IEnumerable_1_2(concreteTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::Zenject::FromBinderNonGeneric> = "To";
            inst fn To_Il2CppArray1(concreteTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::Zenject::FromBinderNonGeneric> = "To";
            inst fn _ToSelf_b__1_0(container: __il::Gc<crate::Zenject::DiContainer>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::IProvider> = "<ToSelf>b__1_0";
            inst fn _To_b__5_0(concreteType: __il::Gc<crate::System::Type>) -> bool = "<To>b__5_0";
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, bindStatement: __il::Gc<crate::Zenject::BindStatement>) = ".ctor";
        }
    }
}
