use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+FactoryArgumentsToChoiceBinder_7")]
cordl_type! {
    #[il2cpp("Zenject", "FactoryArgumentsToChoiceBinder`7", feature = "Zenject+FactoryArgumentsToChoiceBinder_7")]
    class FactoryArgumentsToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>: crate::Zenject::FactoryToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract> {
        methods {
            ctor fn New(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>);
            inst fn WithFactoryArgumentsExplicit(extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>>;
            inst fn WithFactoryArguments_Il2CppArray6(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_T0<T>(param: T) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_TFactoryParam1_TFactoryParam2_1<TFactoryParam1, TFactoryParam2>(param1: TFactoryParam1, param2: TFactoryParam2) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_TFactoryParam1_TFactoryParam2_TFactoryParam3_2<TFactoryParam1, TFactoryParam2, TFactoryParam3>(param1: TFactoryParam1, param2: TFactoryParam2, param3: TFactoryParam3) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_TFactoryParam1_TFactoryParam2_TFactoryParam3_TFactoryParam4_3<TFactoryParam1, TFactoryParam2, TFactoryParam3, TFactoryParam4>(param1: TFactoryParam1, param2: TFactoryParam2, param3: TFactoryParam3, param4: TFactoryParam4) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_TFactoryParam1_TFactoryParam2_TFactoryParam3_TFactoryParam4_TFactoryParam5_4<TFactoryParam1, TFactoryParam2, TFactoryParam3, TFactoryParam4, TFactoryParam5>(param1: TFactoryParam1, param2: TFactoryParam2, param3: TFactoryParam3, param4: TFactoryParam4, param5: TFactoryParam5) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "WithFactoryArguments";
            inst fn WithFactoryArguments_TFactoryParam1_TFactoryParam2_TFactoryParam3_TFactoryParam4_TFactoryParam5_TFactoryParam6_5<TFactoryParam1, TFactoryParam2, TFactoryParam3, TFactoryParam4, TFactoryParam5, TFactoryParam6>(param1: TFactoryParam1, param2: TFactoryParam2, param3: TFactoryParam3, param4: TFactoryParam4, param5: TFactoryParam5, param6: TFactoryParam6) -> __il::Gc<crate::Zenject::FactoryToChoiceBinder_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TContract>> = "WithFactoryArguments";
            inst fn _ctor(bindContainer: __il::Gc<crate::Zenject::DiContainer>, bindInfo: __il::Gc<crate::Zenject::BindInfo>, factoryBindInfo: __il::Gc<crate::Zenject::FactoryBindInfo>) = ".ctor";
        }
    }
}
