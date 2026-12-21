use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DisposableManager")]
cordl_type! {
    #[il2cpp("Zenject", "DisposableManager", feature = "Zenject+DisposableManager")]
    class DisposableManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _disposables: __il::Gc<crate::System::Collections::Generic::List_1<crate::Zenject::DisposableManager_DisposableInfo>>,
            pub _lateDisposables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::DisposableManager_LateDisposableInfo>>>,
            pub _disposed: bool,
            pub _lateDisposed: bool,
        }
        types {
            #[cfg(feature = "Zenject+DisposableManager+DisposableInfo")]
            pub DisposableInfo = crate::Zenject::DisposableManager_DisposableInfo;
            #[cfg(feature = "Zenject+DisposableManager+LateDisposableInfo")]
            pub LateDisposableInfo = crate::Zenject::DisposableManager_LateDisposableInfo;
        }
        methods {
            inst fn AddLate_ILateDisposable0(disposable: __il::Gc<crate::Zenject::ILateDisposable>) = "AddLate";
            inst fn AddLate_i32_1(disposable: __il::Gc<crate::Zenject::ILateDisposable>, priority: i32) = "AddLate";
            inst fn Add_IDisposable0(disposable: __il::Gc<crate::System::IDisposable>) = "Add";
            inst fn Add_i32_1(disposable: __il::Gc<crate::System::IDisposable>, priority: i32) = "Add";
            inst fn Dispose();
            inst fn LateDispose();
            ctor fn New(disposables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::IDisposable>>>, priorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>, lateDisposables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::ILateDisposable>>>, latePriorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>);
            inst fn Remove(disposable: __il::Gc<crate::System::IDisposable>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(disposables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::IDisposable>>>, priorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>, lateDisposables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::ILateDisposable>>>, latePriorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+DisposableManager+DisposableInfo")]
cordl_type! {
    #[il2cpp("Zenject", "DisposableManager/DisposableInfo", feature = "Zenject+DisposableManager+DisposableInfo")]
    struct DisposableManager_DisposableInfo {
        fields {
            pub Disposable: __il::Gc<crate::System::IDisposable>,
            pub Priority: i32,
        }
        methods {
            inst fn _ctor(disposable: __il::Gc<crate::System::IDisposable>, priority: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+DisposableManager+LateDisposableInfo")]
cordl_type! {
    #[il2cpp("Zenject", "DisposableManager/LateDisposableInfo", feature = "Zenject+DisposableManager+LateDisposableInfo")]
    class DisposableManager_LateDisposableInfo: __il::Il2CppObject {
        fields {
            pub LateDisposable: __il::Gc<crate::Zenject::ILateDisposable>,
            pub Priority: i32,
        }
        methods {
            ctor fn New(lateDisposable: __il::Gc<crate::Zenject::ILateDisposable>, priority: i32);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(lateDisposable: __il::Gc<crate::Zenject::ILateDisposable>, priority: i32) = ".ctor";
        }
    }
}
