use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InjectUtil")]
cordl_type! {
    #[il2cpp("Zenject", "InjectUtil", feature = "Zenject+InjectUtil")]
    class InjectUtil: __il::Il2CppObject {
        methods {
            static fn CreateArgList(args: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>;
            static fn CreateArgListExplicit_T0<T>(param: T) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>> = "CreateArgListExplicit";
            static fn CreateArgListExplicit_TParam1_TParam2_1<TParam1, TParam2>(param1: TParam1, param2: TParam2) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>> = "CreateArgListExplicit";
            static fn CreateArgListExplicit_TParam1_TParam2_TParam3_2<TParam1, TParam2, TParam3>(param1: TParam1, param2: TParam2, param3: TParam3) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>> = "CreateArgListExplicit";
            static fn CreateArgListExplicit_TParam1_TParam2_TParam3_TParam4_3<TParam1, TParam2, TParam3, TParam4>(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>> = "CreateArgListExplicit";
            static fn CreateArgListExplicit_TParam1_TParam2_TParam3_TParam4_TParam5_4<TParam1, TParam2, TParam3, TParam4, TParam5>(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>> = "CreateArgListExplicit";
            static fn CreateArgListExplicit_TParam1_TParam2_TParam3_TParam4_TParam5_TParam6_5<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>(param1: TParam1, param2: TParam2, param3: TParam3, param4: TParam4, param5: TParam5, param6: TParam6) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>> = "CreateArgListExplicit";
            static fn CreateTypePair<T>(param: T) -> crate::Zenject::TypeValuePair;
            static fn PopValueWithType(extraArgMap: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>, injectedFieldType: __il::Gc<crate::System::Type>, value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
        }
    }
}
