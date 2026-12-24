use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+KeyedFactoryBase_2")]
cordl_type! {
    #[il2cpp("Zenject", "KeyedFactoryBase`2", feature = "Zenject+KeyedFactoryBase_2")]
    class KeyedFactoryBase_2<TBase, TKey>: __il::Il2CppObject, contract = KeyedFactoryBase_2_Methods {
        implements {
            crate::Zenject::IValidatable,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _typePairs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<TKey, __il::Gc<crate::System::Type>>>>>,
            pub _typeMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, __il::Gc<crate::System::Type>>>,
            pub _fallbackType: __il::Gc<crate::System::Type>,
        }
        methods {
            static fn AddBindingInternal<TDerived>(container: __il::Gc<crate::Zenject::DiContainer>, key: TKey) -> __il::Gc<crate::Zenject::ConditionCopyNonLazyBinder>;
            inst fn GetTypeForKey(key: TKey) -> __il::Gc<crate::System::Type>;
            inst fn HasKey(key: TKey) -> bool;
            inst fn Initialize();
            ctor fn New();
            virtual(6) fn Validate();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenFieldSetter0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter1(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenFieldSetter2(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppObject>);
            static fn __zenInjectMethod0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TKey>>;
            abstract(5) fn get_ProvidedTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            inst fn get_TypeMap() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, __il::Gc<crate::System::Type>>>;
        }
    }
}
