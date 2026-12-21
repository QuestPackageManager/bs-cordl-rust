use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+InitializableManager")]
cordl_type! {
    #[il2cpp("Zenject", "InitializableManager", feature = "Zenject+InitializableManager")]
    class InitializableManager: __il::Il2CppObject {
        fields {
            pub _initializables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::InitializableManager_InitializableInfo>>>,
            pub _hasInitialized: bool,
        }
        types {
            #[cfg(feature = "Zenject+InitializableManager+InitializableInfo")]
            pub InitializableInfo = crate::Zenject::InitializableManager_InitializableInfo;
        }
        methods {
            inst fn Add_IInitializable0(initializable: __il::Gc<crate::Zenject::IInitializable>) = "Add";
            inst fn Add_i32_1(initializable: __il::Gc<crate::Zenject::IInitializable>, priority: i32) = "Add";
            inst fn Initialize();
            ctor fn New(initializables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IInitializable>>>, priorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(initializables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IInitializable>>>, priorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+InitializableManager+InitializableInfo")]
cordl_type! {
    #[il2cpp("Zenject", "InitializableManager/InitializableInfo", feature = "Zenject+InitializableManager+InitializableInfo")]
    class InitializableManager_InitializableInfo: __il::Il2CppObject {
        fields {
            pub Initializable: __il::Gc<crate::Zenject::IInitializable>,
            pub Priority: i32,
        }
        methods {
            ctor fn New(initializable: __il::Gc<crate::Zenject::IInitializable>, priority: i32);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(initializable: __il::Gc<crate::Zenject::IInitializable>, priority: i32) = ".ctor";
        }
    }
}
