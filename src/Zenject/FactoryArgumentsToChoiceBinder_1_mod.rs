use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryArgumentsToChoiceBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryArgumentsToChoiceBinder`1", feature = "Zenject+FactoryArgumentsToChoiceBinder_1")]
    class FactoryArgumentsToChoiceBinder_1<TContract>: crate::Zenject::FactoryToChoiceBinder_1<TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn WithFactoryArgumentsExplicit(extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_1<TContract>>;
            inst fn WithFactoryArguments_Il2CppArray6(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_1<TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_T0<T>(param: T) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_1<TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_TParam1_TParam2_1<TParam1, TParam2>(param1: TParam1, param2: TParam2) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_1<TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_TParam1_TParam2_TParam3_2<TParam1, TParam2, TParam3>(param1: TParam1, param2: TParam2, param3: TParam3) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_1<TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_TParam1_TParam2_TParam3_TParam4_3<TParam1, TParam2, TParam3, TParam4>(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_1<TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_TParam1_TParam2_TParam3_TParam4_TParam5_4<TParam1, TParam2, TParam3, TParam4, TParam5>(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_1<TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_TParam1_TParam2_TParam3_TParam4_TParam5_TParam6_5<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5, param6: TParam6) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_1<TContract>> = "WithFactoryArguments";
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}
