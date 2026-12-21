use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+PlaceholderFactory_6")]
cordl_type! {
    #[il2cpp("Zenject", "PlaceholderFactory`6", feature = "Zenject+PlaceholderFactory_6")]
    class PlaceholderFactory_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>: crate::Zenject::PlaceholderFactoryBase_1<TValue> {
        implements {
            crate::Zenject::IFactory,
            crate::Zenject::IFactory_6<TParam1, TParam2, TParam3, TParam4, TParam5, TValue>,
        }
        methods {
            virtual(8) fn Create(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5) -> TValue;
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            inst fn get_ParamTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
        }
    }
}
