use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ArgConditionCopyNonLazyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "ArgConditionCopyNonLazyBinder", feature = "Zenject+ArgConditionCopyNonLazyBinder")]
    class ArgConditionCopyNonLazyBinder: crate::Zenject::InstantiateCallbackConditionCopyNonLazyBinder {
        methods {
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            inst fn WithArgumentsExplicit(extraArgs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::Zenject::TypeValuePair>>) -> __il::Gc<crate::Zenject::InstantiateCallbackConditionCopyNonLazyBinder>;
            inst fn WithArguments_Il2CppArray6(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::Zenject::InstantiateCallbackConditionCopyNonLazyBinder> = "WithArguments";
            inst fn WithArguments_T0<T>(param: T) -> __il::Gc<crate::Zenject::InstantiateCallbackConditionCopyNonLazyBinder> = "WithArguments";
            inst fn WithArguments_TParam1_TParam2_1<TParam1, TParam2>(param1: TParam1, param2: TParam2) -> __il::Gc<crate::Zenject::InstantiateCallbackConditionCopyNonLazyBinder> = "WithArguments";
            inst fn WithArguments_TParam1_TParam2_TParam3_2<TParam1, TParam2, TParam3>(param1: TParam1, param2: TParam2, param3: TParam3) -> __il::Gc<crate::Zenject::InstantiateCallbackConditionCopyNonLazyBinder> = "WithArguments";
            inst fn WithArguments_TParam1_TParam2_TParam3_TParam4_3<TParam1, TParam2, TParam3, TParam4>(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4) -> __il::Gc<crate::Zenject::InstantiateCallbackConditionCopyNonLazyBinder> = "WithArguments";
            inst fn WithArguments_TParam1_TParam2_TParam3_TParam4_TParam5_4<TParam1, TParam2, TParam3, TParam4, TParam5>(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5) -> __il::Gc<crate::Zenject::InstantiateCallbackConditionCopyNonLazyBinder> = "WithArguments";
            inst fn WithArguments_TParam1_TParam2_TParam3_TParam4_TParam5_TParam6_5<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5, param6: TParam6) -> __il::Gc<crate::Zenject::InstantiateCallbackConditionCopyNonLazyBinder> = "WithArguments";
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::BindInfo>) = ".ctor";
        }
    }
}
