use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+BindInfo")]
cordl_type! {
    #[il2cpp("Zenject", "BindInfo", feature = "Zenject+BindInfo")]
    class BindInfo: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub MarkAsCreationBinding: bool,
            pub MarkAsUniqueSingleton: bool,
            pub ConcreteIdentifier: __il::Gc<__il::Il2CppObject>,
            pub SaveProvider: bool,
            pub OnlyBindIfNotBound: bool,
            pub RequireExplicitScope: bool,
            pub Identifier: __il::Gc<__il::Il2CppObject>,
            pub ContractTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>,
            pub BindingInheritanceMethod: crate::Zenject::BindingInheritanceMethods,
            pub InvalidBindResponse: crate::Zenject::InvalidBindResponses,
            pub NonLazy: bool,
            pub Condition: __il::Gc<crate::Zenject::BindingCondition>,
            pub ToChoice: crate::Zenject::ToChoices,
            pub ContextInfo: __il::Gc<__il::Il2CppString>,
            pub ToTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>,
            pub Scope: crate::Zenject::ScopeTypes,
            pub Arguments: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::TypeValuePair>>,
            pub InstantiatedCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::Zenject::InjectContext>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn Reset();
            inst fn SetContextInfo(contextInfo: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
