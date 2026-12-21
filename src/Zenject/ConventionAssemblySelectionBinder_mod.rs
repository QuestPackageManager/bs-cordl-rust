use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ConventionAssemblySelectionBinder")]
cordl_type! {
    #[il2cpp("Zenject", "ConventionAssemblySelectionBinder", feature = "Zenject+ConventionAssemblySelectionBinder")]
    class ConventionAssemblySelectionBinder: __il::Il2CppObject {
        fields {
            pub _BindInfo_k__BackingField: __il::Gc<crate::Zenject::ConventionBindInfo>,
        }
        methods {
            inst fn FromAllAssemblies();
            inst fn FromAssembliesContaining_IEnumerable_1_1(types: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>) = "FromAssembliesContaining";
            inst fn FromAssembliesContaining_Il2CppArray0(types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = "FromAssembliesContaining";
            inst fn FromAssembliesWhere(predicate: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Reflection::Assembly>, bool>>);
            inst fn FromAssemblies_IEnumerable_1_1(assemblies: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Reflection::Assembly>>>) = "FromAssemblies";
            inst fn FromAssemblies_Il2CppArray0(assemblies: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::Assembly>>>) = "FromAssemblies";
            inst fn FromAssembly(assembly: __il::Gc<crate::System::Reflection::Assembly>);
            inst fn FromAssemblyContaining<T>();
            inst fn FromThisAssembly();
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::ConventionBindInfo>);
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::ConventionBindInfo>) = ".ctor";
            inst fn get_BindInfo() -> __il::Gc<crate::Zenject::ConventionBindInfo>;
            inst fn set_BindInfo(value: __il::Gc<crate::Zenject::ConventionBindInfo>);
        }
    }
}
