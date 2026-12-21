use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ConventionFilterTypesBinder")]
cordl_type! {
    #[il2cpp("Zenject", "ConventionFilterTypesBinder", feature = "Zenject+ConventionFilterTypesBinder")]
    class ConventionFilterTypesBinder: crate::Zenject::ConventionAssemblySelectionBinder {
        methods {
            inst fn DerivingFromOrEqual_0<T>() -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "DerivingFromOrEqual";
            inst fn DerivingFromOrEqual_Type1(parentType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "DerivingFromOrEqual";
            inst fn DerivingFrom_0<T>() -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "DerivingFrom";
            inst fn DerivingFrom_Type1(parentType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "DerivingFrom";
            inst fn InNamespace(ns: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            inst fn InNamespaces_IEnumerable_1_1(namespaces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "InNamespaces";
            inst fn InNamespaces_Il2CppArray0(namespaces: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "InNamespaces";
            static fn IsInNamespace(_cordl_type: __il::Gc<crate::System::Type>, requiredNs: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MatchingRegex_Il2CppString0(pattern: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "MatchingRegex";
            inst fn MatchingRegex_Il2CppString_RegexOptions1(pattern: __il::Gc<__il::Il2CppString>, options: crate::System::Text::RegularExpressions::RegexOptions) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "MatchingRegex";
            inst fn MatchingRegex_Regex2(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "MatchingRegex";
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::ConventionBindInfo>);
            inst fn Where(predicate: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Type>, bool>>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            inst fn WithAttributeWhere<T>(predicate: __il::Gc<crate::System::Func_2<T, bool>>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            inst fn WithAttribute_0<T>() -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "WithAttribute";
            inst fn WithAttribute_Type1(attribute: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "WithAttribute";
            inst fn WithPrefix(prefix: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            inst fn WithSuffix(suffix: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder>;
            inst fn WithoutAttribute_0<T>() -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "WithoutAttribute";
            inst fn WithoutAttribute_Type1(attribute: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::ConventionFilterTypesBinder> = "WithoutAttribute";
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::ConventionBindInfo>) = ".ctor";
        }
    }
}
