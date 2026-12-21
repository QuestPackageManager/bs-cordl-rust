use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ConventionBindInfo")]
cordl_type! {
    #[il2cpp("Zenject", "ConventionBindInfo", feature = "Zenject+ConventionBindInfo")]
    class ConventionBindInfo: __il::Il2CppObject {
        fields {
            pub _typeFilters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Func_2<__il::Gc<crate::System::Type>, bool>>>>,
            pub _assemblyFilters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Func_2<__il::Gc<crate::System::Reflection::Assembly>, bool>>>>,
        }
        methods {
            inst fn AddAssemblyFilter(predicate: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Reflection::Assembly>, bool>>);
            inst fn AddTypeFilter(predicate: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Type>, bool>>);
            inst fn GetAllAssemblies() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Reflection::Assembly>>>;
            inst fn GetTypes(assembly: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            ctor fn New();
            static fn NoDomainReloadInit();
            inst fn ResolveTypes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>;
            inst fn ShouldIncludeAssembly(assembly: __il::Gc<crate::System::Reflection::Assembly>) -> bool;
            inst fn ShouldIncludeType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            inst fn _ResolveTypes_b__10_0(assembly: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>> = "<ResolveTypes>b__10_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
