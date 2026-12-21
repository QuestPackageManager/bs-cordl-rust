use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PlaceholderFactory_1")]
cordl_type! {
    #[il2cpp("Zenject", "PlaceholderFactory`1", feature = "Zenject+PlaceholderFactory_1")]
    class PlaceholderFactory_1<TValue>: crate::Zenject::PlaceholderFactoryBase_1<TValue> {
        implements {
            crate::Zenject::IFactory,
            crate::Zenject::IFactory_1<TValue>,
        }
        methods {
            virtual(8) fn Create() -> TValue;
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            inst fn get_ParamTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
        }
    }
}
