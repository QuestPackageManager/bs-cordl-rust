use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+KeyedFactory_5")]
cordl_type! {
    #[il2cpp("Zenject", "KeyedFactory`5", feature = "Zenject+KeyedFactory_5")]
    class KeyedFactory_5<TBase, TKey, TParam1, TParam2, TParam3>: crate::Zenject::KeyedFactoryBase_2<TBase, TKey> {
        methods {
            virtual(7) fn Create(key: TKey, param1: TParam1, param2: TParam2, param3: TParam3) -> TBase;
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_ProvidedTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
        }
    }
}
